//! In plain words and The details for power and sample size (P2h) of the nine tests. The reader
//! writes them into the saved result.

use serde_json::Value;

use super::{chance, cutoff, join, m, num, p};

/// How many rows of the table plain words tell; the table gives the rest.
const TOLD: usize = 4;

words! {
    plainPwIntro: "This works out, before you collect data, how likely a test is to notice a real difference. That is the power: the chance of noticing a difference of a given size when it is really there.", "Esto calcula, antes de juntar datos, qué tan probable es que una prueba note una diferencia real. Eso es la potencia: la probabilidad de notar una diferencia de cierto tamaño cuando de verdad existe.";
    plainPwCutoff: "The test calls a result real only when luck alone would give it less often than {cutoff}: that cutoff is the significance level, how rare a result must be before you stop blaming luck.", "La prueba da un resultado por real solo cuando el puro azar lo daría con menos frecuencia que {cutoff}: ese umbral es el nivel de significancia, qué tan raro debe ser un resultado para dejar de culparle al azar.";
    plainPwEffMean: "a true average {effect} away from the target", "un promedio verdadero a {effect} del objetivo";
    plainPwEffPaired: "an average gap of {effect} within pairs", "una diferencia promedio de {effect} dentro de los pares";
    plainPwEffTwo: "a gap of {effect} between the two averages", "una diferencia de {effect} entre los dos promedios";
    plainPwEffOneP: "a true share of {effect} where you test {p0}", "una proporción verdadera de {effect} donde pruebas {p0}";
    plainPwEffTwoP: "a share of {effect} in the first group where the second has {p2}", "una proporción de {effect} en el primer grupo donde el segundo tiene {p2}";
    plainPwEffSdOne: "a spread {effect} times the one you test", "una dispersión {effect} veces la que pruebas";
    plainPwEffSdTwo: "a spread in the first group {effect} times the second's", "una dispersión en el primer grupo {effect} veces la del segundo";
    plainPwEffVarOne: "a spread whose square is {effect} times that of the one you test", "una dispersión cuyo cuadrado es {effect} veces el de la que pruebas";
    plainPwEffVarTwo: "a spread in the first group whose square is {effect} times the second's", "una dispersión en el primer grupo cuyo cuadrado es {effect} veces el del segundo";
    plainPwEffAnova: "a largest gap of {effect} between the averages of the {k} levels", "una diferencia mayor de {effect} entre los promedios de los {k} niveles";
    plainPwValues: "{n} values", "{n} valores";
    plainPwValuesEach: "{n} values in each group", "{n} valores en cada grupo";
    plainPwValuesLevel: "{n} values in each level", "{n} valores en cada nivel";
    plainPwPowerRow: "With {size} and {effect}, the test would notice it {chance} (a power of {power}).", "Con {size} y {effect}, la prueba lo notaría {chance} (una potencia de {power}).";
    plainPwSizeRow: "To notice {effect} in at least {target} studies like this, you need {size}; with that many the power is {power}.", "Para notar {effect} en por lo menos {target} estudios así, necesitas {size}; con esos la potencia es {power}.";
    plainPwSizeNone: "No number of values up to a billion notices {effect} that often: it is too small, or on the side the test does not look at.", "Ninguna cantidad de valores hasta mil millones nota {effect} con esa frecuencia: es demasiado chica, o está del lado que la prueba no revisa.";
    plainPwEffectRow: "With {size}, the test notices {effect} {chance}.", "Con {size}, la prueba nota {effect} {chance}.";
    plainPwEffectNone: "With {size}, no difference is noticed that often.", "Con {size}, ninguna diferencia se nota con esa frecuencia.";
    plainPwMore: "The table gives the other {k} rows.", "La tabla da las otras {k} filas.";
    plainPwSpreadGuess: "These numbers lean on your guess of the typical distance of values from their average, {sigma}: if the real spread is larger, you need more values.", "Estos números dependen de lo que supones de la distancia típica de los valores a su promedio, {sigma}: si la dispersión real es mayor, necesitas más valores.";
    plainPwCounts: "These numbers use a quick approximation of the test; with small samples the test's own chance of noticing can differ a little.", "Estos números usan una aproximación rápida de la prueba; con muestras chicas la probabilidad real de notarlo puede cambiar un poco.";
    plainPwBell: "These numbers assume values that follow a bell-shaped curve, most values near the average and fewer far from it.", "Estos números suponen valores que siguen una curva en forma de campana, la mayoría de los valores cerca del promedio y menos lejos de él.";
    plainPwNext: "Next: collect that many values and run the test itself; noticing a real difference at least 80 times in 100 is a common aim.", "Siguiente paso: junta esa cantidad de valores y haz la prueba misma; notar una diferencia real por lo menos 80 veces de cada 100 es una meta común.";

    detailsPwZ: "For the 1-sample Z test, with δ the difference, σ = {sigma} and n values, power = Φ(δ√n/σ − z₁₋α) on one side, and the two tails added for a two-sided test, α = {alpha}.", "Para la prueba Z de 1 muestra, con δ la diferencia, σ = {sigma} y n valores, potencia = Φ(δ√n/σ − z₁₋α) de un lado, y las dos colas sumadas en una prueba de dos lados, α = {alpha}.";
    detailsPwT: "For the t tests, power = P(|T| > t₁₋α/₂) (or one tail) where T is noncentral t with noncentrality δ√n/σ and n − 1 degrees of freedom (paired: σ of the differences; two-sample: δ/(σ√(2/n)) and 2n − 2), σ = {sigma}, α = {alpha}.", "Para las pruebas t, potencia = P(|T| > t₁₋α/₂) (o una cola) donde T es t no central con no centralidad δ√n/σ y n − 1 grados de libertad (pareada: σ de las diferencias; dos muestras: δ/(σ√(2/n)) y 2n − 2), σ = {sigma}, α = {alpha}.";
    detailsPwP: "For proportions, the power is from the normal approximation to the test statistic, with the standard error under H₀ for the critical value and under the alternative for the power, α = {alpha}.", "Para proporciones, la potencia viene de la aproximación normal al estadístico de prueba, con el error estándar bajo H₀ para el valor crítico y bajo la alternativa para la potencia, α = {alpha}.";
    detailsPwChi: "For 1 variance, (n − 1)s²/σ₀² is chi-square with n − 1 degrees of freedom; under the alternative it is that scaled by the variance ratio, which gives the power, α = {alpha}.", "Para 1 varianza, (n − 1)s²/σ₀² es chi-cuadrada con n − 1 grados de libertad; bajo la alternativa es esa escalada por la razón de varianzas, que da la potencia, α = {alpha}.";
    detailsPwF: "For 2 variances, s₁²/s₂² is F with (n − 1, n − 1) degrees of freedom scaled by the variance ratio under the alternative, α = {alpha}.", "Para 2 varianzas, s₁²/s₂² es F con (n − 1, n − 1) grados de libertad escalada por la razón de varianzas bajo la alternativa, α = {alpha}.";
    detailsPwLevene: "For 2 variances by Levene's test, the power is a normal approximation on the log of the ratio of standard deviations, α = {alpha}.", "Para 2 varianzas por la prueba de Levene, la potencia es una aproximación normal en el logaritmo de la razón de desviaciones estándar, α = {alpha}.";
    detailsPwAnova: "For one-way ANOVA with k = {k} levels, the power is from the noncentral F with (k − 1, k(n − 1)) degrees of freedom and λ = n·D²/(2σ²), σ = {sigma}, α = {alpha}.", "Para el ANOVA de un factor con k = {k} niveles, la potencia viene de la F no central con (k − 1, k(n − 1)) grados de libertad y λ = n·D²/(2σ²), σ = {sigma}, α = {alpha}.";
    detailsPwSolve: "Sizes are the smallest whole n whose power reaches the target; effects are found by Brent's method to the target power.", "Los tamaños son el menor n entero cuya potencia alcanza la meta; los efectos se encuentran por el método de Brent para la potencia meta.";
    detailsPwReference: "Reference: Cohen, Statistical Power Analysis for the Behavioral Sciences, 2nd ed. (1988); Chow, Shao and Wang, Sample Size Calculations in Clinical Research, 2nd ed.", "Referencia: Cohen, Statistical Power Analysis for the Behavioral Sciences, 2.ª ed. (1988); Chow, Shao y Wang, Sample Size Calculations in Clinical Research, 2.ª ed.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// In plain words and The details of a power and sample size result.
pub fn power_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let test = meta["test"].as_str().unwrap_or("one-z");
    let solve = value["solve"].as_str().unwrap_or("power");
    let squared = meta["scale"].as_str() != Some("variance");
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let effect = |row: &Value| {
        let e = n("sig6", &row["effect"]);
        match test {
            "one-z" | "one-t" => m("plainPwEffMean", &[("effect", e)]),
            "paired-t" => m("plainPwEffPaired", &[("effect", e)]),
            "two-t" => m("plainPwEffTwo", &[("effect", e)]),
            "one-proportion" => m("plainPwEffOneP", &[("effect", e), ("p0", n("number", &meta["hypothesized"]))]),
            "two-proportions" => m("plainPwEffTwoP", &[("effect", e), ("p2", n("number", &meta["hypothesized"]))]),
            "one-variance" => m(if squared { "plainPwEffSdOne" } else { "plainPwEffVarOne" }, &[("effect", e)]),
            "two-variances" => m(if squared { "plainPwEffSdTwo" } else { "plainPwEffVarTwo" }, &[("effect", e)]),
            _ => m("plainPwEffAnova", &[("effect", e), ("k", n("count", &meta["levels"]))]),
        }
    };
    let size = |row: &Value| {
        m(
            match test {
                "two-t" | "two-proportions" | "two-variances" => "plainPwValuesEach",
                "one-way" => "plainPwValuesLevel",
                _ => "plainPwValues",
            },
            &[("n", n("count", &row["size"]))],
        )
    };
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        told.push(match solve {
            "power" => m(
                "plainPwPowerRow",
                &[
                    ("size", size(row)),
                    ("effect", effect(row)),
                    ("chance", chance(row["power"].as_f64().unwrap_or(f64::NAN))),
                    ("power", n("sig6", &row["power"])),
                ],
            ),
            "size" if row["size"].is_number() => m(
                "plainPwSizeRow",
                &[
                    ("effect", effect(row)),
                    ("target", super::share(row["target"].as_f64().unwrap_or(f64::NAN))),
                    ("size", size(row)),
                    ("power", n("sig6", &row["power"])),
                ],
            ),
            "size" => m("plainPwSizeNone", &[("effect", effect(row))]),
            _ if row["effect"].is_number() => m(
                "plainPwEffectRow",
                &[("size", size(row)), ("effect", effect(row)), ("chance", chance(row["power"].as_f64().unwrap_or(f64::NAN)))],
            ),
            _ => m("plainPwEffectNone", &[("size", size(row))]),
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainPwMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let mut plain = vec![join(vec![p("plainPwIntro"), m("plainPwCutoff", &[("cutoff", cutoff(alpha))])]), join(told)];
    let sigma = n("sig6", &meta["sigma"]);
    plain.push(match test {
        "one-z" | "one-t" | "paired-t" | "two-t" | "one-way" => m("plainPwSpreadGuess", &[("sigma", sigma.clone())]),
        "one-proportion" | "two-proportions" => p("plainPwCounts"),
        _ if meta["method"].as_str() == Some("levene") => p("plainPwCounts"),
        _ => p("plainPwBell"),
    });
    plain.push(p("plainPwNext"));
    let alpha_value = num("number", alpha);
    let details = vec![
        match test {
            "one-z" => m("detailsPwZ", &[("sigma", sigma.clone()), ("alpha", alpha_value.clone())]),
            "one-t" | "paired-t" | "two-t" => m("detailsPwT", &[("sigma", sigma.clone()), ("alpha", alpha_value.clone())]),
            "one-proportion" | "two-proportions" => m("detailsPwP", &[("alpha", alpha_value.clone())]),
            "one-variance" => m("detailsPwChi", &[("alpha", alpha_value.clone())]),
            "two-variances" if meta["method"].as_str() == Some("levene") => m("detailsPwLevene", &[("alpha", alpha_value.clone())]),
            "two-variances" => m("detailsPwF", &[("alpha", alpha_value.clone())]),
            _ => m("detailsPwAnova", &[("k", n("count", &meta["levels"])), ("sigma", sigma), ("alpha", alpha_value)]),
        },
        p("detailsPwSolve"),
        p("detailsPwReference"),
    ];
    (plain, details)
}
