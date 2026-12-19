//! In plain words and The details for sample size for estimation and for tolerance intervals (P2h).
//! The reader writes them into the saved result.

use serde_json::Value;

use super::{chance, join, m, num, p, share};

/// How many rows of the table plain words tell; the table gives the rest.
const TOLD: usize = 4;

words! {
    plainSsWhatMean: "the true average", "el promedio verdadero";
    plainSsWhatShare: "the true share", "la proporción verdadera";
    plainSsWhatRate: "the true rate", "la tasa verdadera";
    plainSsWhatSpread: "the true spread (the typical distance of values from their average)", "la dispersión verdadera (la distancia típica de los valores a su promedio)";
    plainSsWhatSquare: "the square of the true spread", "el cuadrado de la dispersión verdadera";
    plainSsIntro: "This works out how many values you need to pin {what} down: the margin of error is how close you need to be, the true value within that distance of your estimate.", "Esto calcula cuántos valores necesitas para precisar {what}: el margen de error es qué tan cerca necesitas estar, el valor verdadero dentro de esa distancia de tu estimación.";
    plainSsLikely: "Each range is worked out with {level}% confidence: a range worked out this way catches the true value for {share} samples.", "Cada rango se calcula con {level}% de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";
    plainSsSizeBoth: "To get within {margin} on either side, you need {size} {unit}.", "Para quedar a no más de {margin} de cada lado, necesitas {size} {unit}.";
    plainSsSizeBelow: "To get within {margin} below, you need {size} {unit}.", "Para quedar a no más de {margin} por debajo, necesitas {size} {unit}.";
    plainSsSizeAbove: "To get within {margin} above, you need {size} {unit}.", "Para quedar a no más de {margin} por encima, necesitas {size} {unit}.";
    plainSsSizeNone: "No size up to a billion gets within {margin}.", "Ningún tamaño hasta mil millones queda a no más de {margin}.";
    plainSsMarginBoth: "With {size} {unit}, the range reaches {below} below and {above} above the estimate.", "Con {size} {unit}, el rango llega a {below} por debajo y {above} por encima de la estimación.";
    plainSsMarginBelow: "With {size} {unit}, the range reaches {below} below the estimate.", "Con {size} {unit}, el rango llega a {below} por debajo de la estimación.";
    plainSsMarginAbove: "With {size} {unit}, the range reaches {above} above the estimate.", "Con {size} {unit}, el rango llega a {above} por encima de la estimación.";
    plainSsValues: "values", "valores";
    plainSsUnits: "units", "unidades";
    plainSsMore: "The table gives the other {k} rows.", "La tabla da las otras {k} filas.";
    plainSsGuessSpread: "These numbers lean on your guess of the typical distance of values from their average, {planning}: if the real spread is larger, you need more values.", "Estos números dependen de lo que supones de la distancia típica de los valores a su promedio, {planning}: si la dispersión real es mayor, necesitas más valores.";
    plainSsGuessShare: "These numbers lean on your guess of the share, {planning}; a guess of 0.5 is the safe choice when you have no idea, since it needs the most values.", "Estos números dependen de lo que supones de la proporción, {planning}; suponer 0.5 es lo seguro cuando no tienes idea, porque es lo que pide más valores.";
    plainSsGuessRate: "These numbers lean on your guess of the rate, {planning}: if the real rate differs, so does the size you need.", "Estos números dependen de lo que supones de la tasa, {planning}: si la tasa real es distinta, también cambia el tamaño que necesitas.";
    plainSsGuessBell: "These numbers lean on your guess of the spread, {planning}, and assume values that follow a bell-shaped curve, most values near the average and fewer far from it.", "Estos números dependen de lo que supones de la dispersión, {planning}, y suponen valores que siguen una curva en forma de campana, la mayoría de los valores cerca del promedio y menos lejos de él.";
    plainSsNext: "Next: collect that many values, then work the range out from the data you get.", "Siguiente paso: junta esa cantidad de valores y luego calcula el rango con los datos que obtengas.";

    plainTiIntro: "A tolerance interval is a range that covers a given share of everything the process makes, not just its average. This works out how many values you need for one that covers at least {coverage}% of it, with {level}% confidence: a range worked out this way catches at least that share in {share} studies.", "Un intervalo de tolerancia es un rango que cubre cierta parte de todo lo que hace el proceso, no solo su promedio. Esto calcula cuántos valores necesitas para uno que cubra por lo menos el {coverage}% de ello, con {level}% de confianza: un rango calculado así atrapa por lo menos esa parte en {share} estudios.";
    plainTiWide: "So that the range is not needlessly wide, it should cover a set larger share only rarely: {chance}.", "Para que el rango no sea más ancho de lo necesario, debe cubrir una parte mayor fijada solo rara vez: {chance}.";
    plainTiSizeRow: "To cover more than {target}% only that rarely, the method for a bell-shaped curve (most values near the middle, fewer far out) needs {normal} values, and the method for any shape needs {nonparametric}.", "Para cubrir más del {target}% solo así de rara vez, el método para una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) necesita {normal} valores, y el método para cualquier forma necesita {nonparametric}.";
    plainTiSizeNone: "For more than {target}%, one of the methods needs more than a billion values.", "Para más del {target}%, uno de los métodos necesita más de mil millones de valores.";
    plainTiTargetRow: "With {size} values, the range covers more than {normal}% only that rarely by the method for a bell-shaped curve (most values near the middle, fewer far out), and more than {nonparametric}% by the method for any shape.", "Con {size} valores, el rango cubre más del {normal}% solo así de rara vez con el método para una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), y más del {nonparametric}% con el método para cualquier forma.";
    plainTiShort: "With {size} values, though, the method for any shape reaches only {confidence}% confidence, short of the {level}% asked.", "Con {size} valores, eso sí, el método para cualquier forma solo alcanza {confidence}% de confianza, menos del {level}% pedido.";
    plainTiTargetNone: "With {size} values, one of the methods can't reach that confidence.", "Con {size} valores, uno de los métodos no alcanza esa confianza.";
    plainTiLeans: "The method for a bell-shaped curve, most values near the average and fewer far from it, needs far fewer values; the one for any shape needs more but assumes nothing about the shape.", "El método para una curva en forma de campana, la mayoría de los valores cerca del promedio y menos lejos de él, necesita muchos menos valores; el de cualquier forma necesita más pero no supone nada de la forma.";
    plainTiNext: "Next: collect that many values, then work the interval out from the data.", "Siguiente paso: junta esa cantidad de valores y luego calcula el intervalo con los datos.";

    detailsSsMean: "The margin is t(1 − α/2, n − 1)·σ/√n (z(1 − α/2) when σ is known, z(1 − α) or t for a bound), with planning σ = {planning}; each size is the smallest n whose margin is within the target.", "El margen es t(1 − α/2, n − 1)·σ/√n (z(1 − α/2) cuando σ se conoce, z(1 − α) o t para una cota), con σ de planeación = {planning}; cada tamaño es el menor n cuyo margen queda dentro de la meta.";
    detailsSsProportion: "The margins are those of Clopper and Pearson's exact interval at the planning proportion p = {planning}, from the beta distribution; below and above differ unless p = 0.5.", "Los márgenes son los del intervalo exacto de Clopper y Pearson con la proporción de planeación p = {planning}, de la distribución beta; abajo y arriba difieren salvo que p = 0.5.";
    detailsSsRate: "The margins are those of the exact Poisson interval, [χ²(α/2; 2x)/2, χ²(1 − α/2; 2x + 2)/2]/(n·t), at the planning rate {planning} per {length} units.", "Los márgenes son los del intervalo exacto de Poisson, [χ²(α/2; 2x)/2, χ²(1 − α/2; 2x + 2)/2]/(n·t), con la tasa de planeación {planning} por {length} unidades.";
    detailsSsSpread: "The margins are those of the chi-square interval [s√((n − 1)/χ²(1 − α/2)), s√((n − 1)/χ²(α/2))] (squared for a variance) at the planning value {planning}, valid for normal data.", "Los márgenes son los del intervalo chi-cuadrado [s√((n − 1)/χ²(1 − α/2)), s√((n − 1)/χ²(α/2))] (al cuadrado para una varianza) con el valor de planeación {planning}, válido con datos normales.";
    detailsSsReference: "Reference: Meeker, Hahn and Escobar, Statistical Intervals, 2nd ed. (2017), chapters 4 and 8; Clopper and Pearson (1934), Biometrika 26, 404–413.", "Referencia: Meeker, Hahn y Escobar, Statistical Intervals, 2.ª ed. (2017), capítulos 4 y 8; Clopper y Pearson (1934), Biometrika 26, 404–413.";
    detailsTi: "By Faulkenberry and Weeks's criterion: the smallest n whose interval covers at least P = {coverage}% with confidence {level}% and covers more than P* with probability at most δ = {chance}. The normal two-sided factor is Odeh, Chou and Owen's, by quadrature (the one-sided from the noncentral t); the nonparametric interval is the sample's range, whose coverage is Beta(n − 1, 2) (Beta(n, 1) one-sided).", "Por el criterio de Faulkenberry y Weeks: el menor n cuyo intervalo cubre por lo menos P = {coverage}% con confianza de {level}% y cubre más que P* con probabilidad de a lo más δ = {chance}. El factor normal de dos lados es el de Odeh, Chou y Owen, por cuadratura (el de un lado de la t no central); el intervalo no paramétrico es el rango de la muestra, cuya cobertura es Beta(n − 1, 2) (Beta(n, 1) de un lado).";
    detailsTiReference: "Reference: Faulkenberry and Weeks (1968), Technometrics 10, 343–348; Odeh, Chou and Owen (1989), Technometrics 31, 461–468; Meeker, Hahn and Escobar, Statistical Intervals, 2nd ed., chapter 5.", "Referencia: Faulkenberry y Weeks (1968), Technometrics 10, 343–348; Odeh, Chou y Owen (1989), Technometrics 31, 461–468; Meeker, Hahn y Escobar, Statistical Intervals, 2.ª ed., capítulo 5.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// A level given as a percent (95) or a share (0.95), as a share.
fn fraction(value: &Value) -> f64 {
    let level = value.as_f64().unwrap_or(f64::NAN);
    if level > 1.0 { level / 100.0 } else { level }
}

/// In plain words and The details of a sample size for estimation.
pub fn estimation_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let parameter = meta["parameter"].as_str().unwrap_or("mean");
    let interval = meta["interval"].as_str().unwrap_or("two-sided");
    let solve = value["solve"].as_str().unwrap_or("size");
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let what = p(match parameter {
        "proportion" => "plainSsWhatShare",
        "rate" => "plainSsWhatRate",
        "stdev" => "plainSsWhatSpread",
        "variance" => "plainSsWhatSquare",
        _ => "plainSsWhatMean",
    });
    let unit = p(if parameter == "rate" { "plainSsUnits" } else { "plainSsValues" });
    let level = fraction(&meta["level"]);
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        let size = n("count", &row["size"]);
        told.push(match solve {
            "size" if row["size"].is_null() => m("plainSsSizeNone", &[("margin", n("sig6", &row["margin"]))]),
            "size" => m(
                match interval {
                    "lower" => "plainSsSizeBelow",
                    "upper" => "plainSsSizeAbove",
                    _ => "plainSsSizeBoth",
                },
                &[("margin", n("sig6", &row["margin"])), ("size", size), ("unit", unit.clone())],
            ),
            _ => m(
                match interval {
                    "lower" => "plainSsMarginBelow",
                    "upper" => "plainSsMarginAbove",
                    _ => "plainSsMarginBoth",
                },
                &[("size", size), ("unit", unit.clone()), ("below", n("sig6", &row["below"])), ("above", n("sig6", &row["above"]))],
            ),
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainSsMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let planning = n("sig6", &meta["planning"]);
    let plain = vec![
        join(vec![
            m("plainSsIntro", &[("what", what)]),
            m("plainSsLikely", &[("level", n("number", &meta["level"])), ("share", share(level))]),
        ]),
        join(told),
        m(
            match parameter {
                "proportion" => "plainSsGuessShare",
                "rate" => "plainSsGuessRate",
                "stdev" | "variance" => "plainSsGuessBell",
                _ => "plainSsGuessSpread",
            },
            &[("planning", planning.clone())],
        ),
        p("plainSsNext"),
    ];
    let details = vec![
        match parameter {
            "proportion" => m("detailsSsProportion", &[("planning", planning)]),
            "rate" => m("detailsSsRate", &[("planning", planning), ("length", n("sig6", &meta["length"]))]),
            "stdev" | "variance" => m("detailsSsSpread", &[("planning", planning)]),
            _ => m("detailsSsMean", &[("planning", planning)]),
        },
        p("detailsSsReference"),
    ];
    (plain, details)
}

/// In plain words and The details of a sample size for tolerance intervals.
pub fn tolerance_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let solve = value["solve"].as_str().unwrap_or("size");
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let probability = fraction(&meta["probability"]);
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        let complete = row["normal"].is_number() && row["nonparametric"].is_number();
        told.push(match (solve, complete) {
            ("size", true) => m(
                "plainTiSizeRow",
                &[
                    ("target", n("number", &row["target"])),
                    ("normal", n("count", &row["normal"])),
                    ("nonparametric", n("count", &row["nonparametric"])),
                ],
            ),
            ("size", false) => m("plainTiSizeNone", &[("target", n("number", &row["target"]))]),
            (_, true) => {
                let row_said = m(
                    "plainTiTargetRow",
                    &[
                        ("size", n("count", &row["size"])),
                        ("normal", n("sig6", &row["normal"])),
                        ("nonparametric", n("sig6", &row["nonparametric"])),
                    ],
                );
                let short = row["confidence"].as_f64().zip(meta["level"].as_f64()).is_some_and(|(got, asked)| got + 0.005 < asked);
                if short {
                    join(vec![
                        row_said,
                        m(
                            "plainTiShort",
                            &[
                                ("size", n("count", &row["size"])),
                                ("confidence", n("sig4", &row["confidence"])),
                                ("level", n("number", &meta["level"])),
                            ],
                        ),
                    ])
                } else {
                    row_said
                }
            }
            (_, false) => m("plainTiTargetNone", &[("size", n("count", &row["size"]))]),
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainSsMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let plain = vec![
        join(vec![
            m(
                "plainTiIntro",
                &[
                    ("coverage", n("number", &meta["coverage"])),
                    ("level", n("number", &meta["level"])),
                    ("share", share(fraction(&meta["level"]))),
                ],
            ),
            m("plainTiWide", &[("chance", chance(probability))]),
        ]),
        join(told),
        p("plainTiLeans"),
        p("plainTiNext"),
    ];
    let details = vec![
        m(
            "detailsTi",
            &[
                ("coverage", n("number", &meta["coverage"])),
                ("level", n("number", &meta["level"])),
                ("chance", n("number", &meta["probability"])),
            ],
        ),
        p("detailsTiReference"),
    ];
    (plain, details)
}
