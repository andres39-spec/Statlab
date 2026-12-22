//! In plain words and The details for power and sample size of 2-level factorial and
//! Plackett-Burman designs (P7i). The reader writes them into the saved result.

use serde_json::Value;

use super::{chance, cutoff, join, m, num, p};

/// How many rows of the table plain words tell; the table gives the rest.
const TOLD: usize = 4;

words! {
    plainDesIntro: "This works out, before you run the experiment, how likely it is to notice a setting that really changes the result. A setting's effect is how much the average result moves when that setting goes from its low level to its high one, and the power is the chance of noticing an effect of a given size when it is really there.", "Esto calcula, antes de hacer el experimento, qué tan probable es notar un ajuste que de verdad cambia el resultado. El efecto de un ajuste es cuánto se mueve el resultado promedio cuando ese ajuste pasa de su nivel bajo a su nivel alto, y la potencia es la probabilidad de notar un efecto de cierto tamaño cuando de verdad existe.";
    plainDesFactorial: "The plan tries every one of {corners} combinations of high and low levels of {k} settings, and each copy of the plan runs all of them once.", "El plan prueba cada una de {corners} combinaciones de niveles altos y bajos de {k} ajustes, y cada copia del plan las corre todas una vez.";
    plainDesFraction: "The plan tries {corners} of the {all} combinations of high and low levels of {k} settings, chosen so that each setting is high in half of them, and each copy of the plan runs all {corners} once.", "El plan prueba {corners} de las {all} combinaciones de niveles altos y bajos de {k} ajustes, elegidas para que cada ajuste esté alto en la mitad de ellas, y cada copia del plan las corre todas una vez.";
    plainDesPb: "The plan screens {k} settings in {corners} runs, each setting high in half of them and low in the other half, and each copy of the plan runs all of them once.", "El plan revisa {k} ajustes en {corners} corridas, cada ajuste alto en la mitad de ellas y bajo en la otra mitad, y cada copia del plan las corre todas una vez.";
    plainDesCopies: "{r} copies of the plan", "{r} copias del plan";
    plainDesCopy: "one copy of the plan", "una copia del plan";
    plainDesPowerRow: "With {copies} ({runs} runs in all), the experiment would notice an effect of {effect} {chance} (a power of {power}).", "Con {copies} ({runs} corridas en total), el experimento notaría un efecto de {effect} {chance} (una potencia de {power}).";
    plainDesNoTest: "With {copies} ({runs} runs in all), no runs are left over to judge the ordinary scatter between runs, so the experiment cannot tell a real effect from luck: add copies or runs with every setting halfway, or study fewer settings at once.", "Con {copies} ({runs} corridas en total), no sobran corridas para juzgar la dispersión ordinaria entre corridas, así que el experimento no puede distinguir un efecto real del azar: agrega copias o corridas con cada ajuste a la mitad, o estudia menos ajustes a la vez.";
    plainDesRepRow: "To notice an effect of {effect} in at least {target} experiments like this, you need {copies} ({runs} runs in all); with that many the power is {power}.", "Para notar un efecto de {effect} en por lo menos {target} experimentos así, necesitas {copies} ({runs} corridas en total); con esas la potencia es {power}.";
    plainDesRepNone: "No number of copies up to a million notices an effect of {effect} that often.", "Ninguna cantidad de copias hasta un millón nota un efecto de {effect} con esa frecuencia.";
    plainDesEffectRow: "With {copies} ({runs} runs in all), the experiment notices an effect of {effect} {chance}.", "Con {copies} ({runs} corridas en total), el experimento nota un efecto de {effect} {chance}.";
    plainDesEffectNone: "With {copies} ({runs} runs in all), no effect is noticed that often.", "Con {copies} ({runs} corridas en total), ningún efecto se nota con esa frecuencia.";
    plainDesEffectAny: "With {copies} ({runs} runs in all), even no effect at all is flagged that often by luck alone, so every effect reaches that power; aim for a higher power.", "Con {copies} ({runs} corridas en total), incluso sin efecto alguno el puro azar lo señala con esa frecuencia, así que todo efecto alcanza esa potencia; apunta a una potencia mayor.";
    plainDesSpread: "These numbers lean on your guess of the ordinary scatter between runs made at the same settings, a typical distance of {sigma} from their average: if the real scatter is larger, you need more runs.", "Estos números dependen de lo que supones de la dispersión ordinaria entre corridas hechas con los mismos ajustes, una distancia típica de {sigma} a su promedio: si la dispersión real es mayor, necesitas más corridas.";
    plainDesCenters: "Runs with every setting halfway between its levels help judge the scatter and show whether the result bends between the levels, but they make no effect any sharper: only more copies of the plan do.", "Las corridas con cada ajuste a la mitad entre sus niveles ayudan a juzgar la dispersión y muestran si el resultado se curva entre los niveles, pero no hacen más nítido ningún efecto: solo más copias del plan lo hacen.";
    plainDesNext: "Next: build the design with that many copies, run it in random order and analyze it; noticing a real effect at least 80 times in 100 is a common aim.", "Siguiente paso: crea el diseño con esas copias, córrelo en orden aleatorio y analízalo; notar un efecto real por lo menos 80 veces de cada 100 es una meta común.";

    detailsDesMethod: "Each effect Δ is the mean of N/2 runs less the mean of the other N/2, N = {corners}·r corner runs, so Var(Δ̂) = 4σ²/N; the power is P(|T′| > t₁₋α/₂,ν) with T′ noncentral t, δ = (Δ/σ)·√N/2, σ = {sigma}, α = {alpha}.", "Cada efecto Δ es la media de N/2 corridas menos la media de las otras N/2, N = {corners}·r corridas de esquina, así que Var(Δ̂) = 4σ²/N; la potencia es P(|T′| > t₁₋α/₂,ν) con T′ t no central, δ = (Δ/σ)·√N/2, σ = {sigma}, α = {alpha}.";
    detailsDesDf: "ν is the runs less the model's {terms} terms, one for each block past the first, one for the center points' term and one for the constant; center points add to ν but not to N.", "ν son las corridas menos los {terms} términos del modelo, uno por cada bloque después del primero, uno por el término de los puntos centrales y uno por la constante; los puntos centrales suman a ν pero no a N.";
    detailsDesSolve: "Replicates are the fewest whose power reaches the target; effects are found by Brent's method to the target power.", "Las réplicas son las menos cuya potencia alcanza la meta; los efectos se encuentran por el método de Brent para la potencia meta.";
    detailsDesReference: "Reference: Montgomery, Design and Analysis of Experiments, 8th ed. (2013), chapters 6 and 8; Cohen, Statistical Power Analysis for the Behavioral Sciences, 2nd ed. (1988).", "Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed. (2013), capítulos 6 y 8; Cohen, Statistical Power Analysis for the Behavioral Sciences, 2.ª ed. (1988).";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// In plain words and The details of a design's power result.
pub fn design_power_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let solve = value["solve"].as_str().unwrap_or("power");
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let copies = |row: &Value| {
        if row["replicates"].as_f64() == Some(1.0) {
            p("plainDesCopy")
        } else {
            m("plainDesCopies", &[("r", n("count", &row["replicates"]))])
        }
    };
    let runs = |row: &Value| n("count", &row["runs"]);
    let no_test = |row: &Value| row["df"].as_f64().is_some_and(|df| df < 1.0);
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        told.push(match solve {
            _ if no_test(row) => m("plainDesNoTest", &[("copies", copies(row)), ("runs", runs(row))]),
            "power" => m(
                "plainDesPowerRow",
                &[
                    ("copies", copies(row)),
                    ("runs", runs(row)),
                    ("effect", n("sig6", &row["effect"])),
                    ("chance", chance(row["power"].as_f64().unwrap_or(f64::NAN))),
                    ("power", n("sig6", &row["power"])),
                ],
            ),
            "replicates" if row["replicates"].is_number() => m(
                "plainDesRepRow",
                &[
                    ("effect", n("sig6", &row["effect"])),
                    ("target", super::share(row["target"].as_f64().unwrap_or(f64::NAN))),
                    ("copies", copies(row)),
                    ("runs", runs(row)),
                    ("power", n("sig6", &row["power"])),
                ],
            ),
            "replicates" => m("plainDesRepNone", &[("effect", n("sig6", &row["effect"]))]),
            _ if row["effect"].is_number() => m(
                "plainDesEffectRow",
                &[
                    ("copies", copies(row)),
                    ("runs", runs(row)),
                    ("effect", n("sig6", &row["effect"])),
                    ("chance", chance(row["power"].as_f64().unwrap_or(f64::NAN))),
                ],
            ),
            // A target at or below the level: luck alone flags that often, so any effect reaches it.
            _ if row["target"].as_f64().is_some_and(|target| target <= alpha) => {
                m("plainDesEffectAny", &[("copies", copies(row)), ("runs", runs(row))])
            }
            _ => m("plainDesEffectNone", &[("copies", copies(row)), ("runs", runs(row))]),
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainPwMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let all = meta["factors"].as_f64().map_or(f64::NAN, |k| 2f64.powf(k));
    let design = if meta["design"].as_str() == Some("factorial") && meta["corners"].as_f64().is_some_and(|c| c < all) {
        m("plainDesFraction", &[("corners", n("count", &meta["corners"])), ("all", num("count", all)), ("k", n("count", &meta["factors"]))])
    } else if meta["design"].as_str() == Some("factorial") {
        m("plainDesFactorial", &[("corners", n("count", &meta["corners"])), ("k", n("count", &meta["factors"]))])
    } else {
        m("plainDesPb", &[("k", n("count", &meta["factors"])), ("corners", n("count", &meta["corners"]))])
    };
    let mut plain = vec![join(vec![p("plainDesIntro"), m("plainPwCutoff", &[("cutoff", cutoff(alpha))]), design]), join(told)];
    let sigma = n("sig6", &meta["sigma"]);
    let mut caveats = vec![m("plainDesSpread", &[("sigma", sigma.clone())])];
    if meta["centers"].as_f64().is_some_and(|c| c > 0.0) {
        caveats.push(p("plainDesCenters"));
    }
    plain.push(join(caveats));
    plain.push(p("plainDesNext"));
    let details = vec![
        m("detailsDesMethod", &[("corners", n("count", &meta["corners"])), ("sigma", sigma), ("alpha", num("number", alpha))]),
        m("detailsDesDf", &[("terms", n("count", &meta["terms"]))]),
        p("detailsDesSolve"),
        p("detailsDesReference"),
    ];
    (plain, details)
}
