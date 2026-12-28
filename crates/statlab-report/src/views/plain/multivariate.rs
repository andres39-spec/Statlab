//! In plain words and The details for the multivariate control charts (P8c): T², the generalized
//! variance and the MEWMA, with the words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Tables and charts.
    mvSummary: "Summary", "Resumen";
    mvSettings: "The chart", "La gráfica";
    mvItem: "Item", "Concepto";
    mvValue: "Value", "Valor";
    mvVariables: "Variables", "Variables";
    mvSize: "Subgroup size", "Tamaño de subgrupo";
    mvPoints: "Points", "Puntos";
    mvPhase1: "UCL for the baseline's points (Phase I)", "LSC para los puntos de la base (fase I)";
    mvPhase2: "UCL for later points (Phase II)", "LSC para los puntos posteriores (fase II)";
    mvUcl: "UCL", "LSC";
    mvLcl: "LCL", "LIC";
    mvCenter: "Center line", "Línea central";
    mvMedian: "Median of the statistic in control", "Mediana del estadístico bajo control";
    mvAlpha: "False-alarm rate α", "Tasa de falsas alarmas α";
    mvSigma: "|Σ| estimated", "|Σ| estimada";
    mvSigmaGiven: "|Σ| (given)", "|Σ| (dada)";
    mvB1: "b₁", "b₁";
    mvB2: "b₂", "b₂";
    mvK: "K", "K";
    mvH: "Limit h", "Límite h";
    mvHGiven: "Limit h (given)", "Límite h (dado)";
    mvLambda: "Weight λ", "Peso λ";
    mvArl: "In-control average run length", "Longitud promedio de racha bajo control";
    mvBaseline: "Observations or subgroups behind the parameters", "Observaciones o subgrupos detrás de los parámetros";
    mvGivenWord: "Given", "Dados";
    mvVariablesTable: "Each variable's center and standard deviation", "Centro y desviación estándar de cada variable";
    mvVariable: "Variable", "Variable";
    mvMean: "Mean", "Media";
    mvStDev: "Standard deviation", "Desviación estándar";
    mvPointsTable: "Points", "Puntos";
    mvObservation: "Observation", "Observación";
    mvSubgroup: "Subgroup", "Subgrupo";
    mvTSquared: "T²", "T²";
    mvDet: "Generalized variance |S|", "Varianza generalizada |S|";
    mvMewma: "MEWMA T²", "T² de MEWMA";
    mvSignal: "Signal", "Señal";
    mvYes: "Yes", "Sí";
    mvZOf: "z of {name}", "z de {name}";
    mvSdOf: "s of {name}", "s de {name}";
    mvTSquaredChart: "T² chart of {names}", "Gráfica T² de {names}";
    mvGvChart: "Generalized variance chart of {names}", "Gráfica de varianza generalizada de {names}";
    mvMewmaChart: "MEWMA chart of {names}", "Gráfica MEWMA de {names}";
    mvKey: "Points past the limit are red; the center line is the median in control.", "Los puntos más allá del límite están en rojo; la línea central es la mediana bajo control.";
    mvKeyGv: "Points past the limits are red.", "Los puntos fuera de los límites están en rojo.";
    mvUclLine: "UCL", "LSC";
    mvMedianLine: "Median", "Mediana";
    mvCenterLine: "Center", "Centro";
    mvLclLine: "LCL", "LIC";
    glossaryMvTSquared: "Hotelling's T², a point's squared distance from the mean vector weighed by the covariance matrix, (x − x̄)′S⁻¹(x − x̄), so a combination the variables seldom take counts as far even when each value alone is ordinary.", "la T² de Hotelling, la distancia al cuadrado de un punto al vector de medias ponderada por la matriz de covarianzas, (x − x̄)′S⁻¹(x − x̄), así que una combinación que las variables rara vez toman cuenta como lejana aunque cada valor por sí solo sea ordinario.";
    glossaryMvDet: "the determinant |S| of a subgroup's covariance matrix, one number for the joint spread of several variables, which grows when any spreads more or when they stop moving together.", "el determinante |S| de la matriz de covarianzas de un subgrupo, un número para la dispersión conjunta de varias variables, que crece cuando alguna se dispersa más o cuando dejan de moverse juntas.";
    glossaryMvMewma: "the multivariate EWMA's statistic, the T² of an exponentially weighted moving average of the observations' vectors, which builds up small lasting shifts of the mean vector.", "el estadístico de la EWMA multivariada, la T² de un promedio móvil ponderado exponencialmente de los vectores de observaciones, que acumula cambios pequeños y duraderos del vector de medias.";
    // Readings.
    mvReadNone: "No point is past the limits.", "Ningún punto está fuera de los límites.";
    mvReadSignals: "Past the limits at {list}.", "Fuera de los límites en {list}.";
    mvListMore: "{list} and {more} more", "{list} y {more} más";
    // In plain words.
    plainMvT: "This control chart follows {names} together, in time order, and gives each point one number for how far it sits from the usual combination of the {count} measurements, allowing for how they usually move together.", "Esta gráfica de control sigue {names} juntas, en el orden en que se tomaron, y le da a cada punto un número de qué tan lejos queda de la combinación usual de las {count} mediciones, tomando en cuenta cómo se mueven juntas normalmente.";
    plainMvTWhy: "A point can be unusual as a combination even when each measurement alone looks ordinary, such as a part that is long and narrow at once when length and width usually grow together.", "Un punto puede ser raro como combinación aunque cada medición por sí sola se vea ordinaria, como una pieza larga y angosta a la vez cuando el largo y el ancho suelen crecer juntos.";
    plainMvGroups: "Each point is the average of a small group of measurements taken together.", "Cada punto es el promedio de un grupo pequeño de mediciones tomadas juntas.";
    plainMvTLimit: "The control limit, the edge of ordinary, expected variation, is {ucl}; the number is never below 0, so there is no lower limit, and half the points of a steady process lie below {center}.", "El límite de control, la orilla de la variación ordinaria y esperada, es {ucl}; el número nunca es menor que 0, así que no hay límite inferior, y la mitad de los puntos de un proceso estable quedan por debajo de {center}.";
    plainMvTPhase2: "The first {m} points set the usual combination and are checked against {ucl1}; later points are checked against a wider limit, {ucl2}, since the usual combination is only an estimate.", "Los primeros {m} puntos fijan la combinación usual y se revisan contra {ucl1}; los puntos posteriores se revisan contra un límite más ancho, {ucl2}, porque la combinación usual es solo una estimación.";
    plainMvTGiven: "The usual combination is the one you gave.", "La combinación usual es la que diste.";
    plainMvGv: "This control chart follows how much {names} spread inside each small group of measurements taken together, in time order, as one number that grows when any of them spreads more or when they stop moving together.", "Esta gráfica de control sigue cuánto se dispersan {names} dentro de cada grupo pequeño de mediciones tomadas juntas, en el orden en que se tomaron, como un número que crece cuando alguna se dispersa más o cuando dejan de moverse juntas.";
    plainMvGvLimits: "Its control limits, the edges of ordinary, expected variation, are {lower} and {upper}, about a center of {center}.", "Sus límites de control, las orillas de la variación ordinaria y esperada, son {lower} y {upper}, alrededor de un centro de {center}.";
    plainMvMewma: "This control chart follows {names} together, in time order, through a running average that gives the newest point a weight of {lambda} and older points less and less, so a small shift that lasts builds up until it shows.", "Esta gráfica de control sigue {names} juntas, en el orden en que se tomaron, con un promedio continuo que le da al punto más nuevo un peso de {lambda} y a los anteriores cada vez menos, así que un cambio pequeño que dura se va acumulando hasta que se nota.";
    plainMvMewmaLimitArl: "It signals when its number passes {h}, set so that a steady process gives a false alarm only about once every {arl} points on average.", "Señala cuando su número pasa de {h}, fijado para que un proceso estable dé una falsa alarma solo cerca de una vez cada {arl} puntos en promedio.";
    plainMvMewmaLimitGiven: "It signals when its number passes {h}, the limit you gave.", "Señala cuando su número pasa de {h}, el límite que diste.";
    plainMvNone: "No point passes the limit: the measurements show no sign of a change beyond their ordinary ups and downs.", "Ningún punto pasa el límite: las mediciones no muestran señal de un cambio más allá de sus subidas y bajadas ordinarias.";
    plainMvSignals: "{count} of {points} points pass the limit, at {list}: something unusual happened there.", "{count} de {points} puntos pasan el límite, en {list}: ahí pasó algo fuera de lo común.";
    plainMvSignalOne: "One of {points} points passes the limit, at {list}: something unusual happened there.", "Uno de {points} puntos pasa el límite, en {list}: ahí pasó algo fuera de lo común.";
    plainMvMewmaFirst: "The number first passes the limit at {first}: the average of the measurements most likely shifted some points before then.", "El número pasa el límite por primera vez en {first}: lo más probable es que el promedio de las mediciones haya cambiado algunos puntos antes.";
    plainMvWhich: "At {point}, the measurement furthest from usual is {name}, {z} typical distances {dir} its center.", "En {point}, la medición más alejada de lo usual es {name}, a {z} distancias típicas {dir} de su centro.";
    plainMvAbove: "above", "por arriba";
    plainMvBelow: "below", "por debajo";
    plainMvGvHigh: "At {point}, the spreads are larger than usual or the measurements no longer move together.", "En {point}, las dispersiones son más grandes que lo usual o las mediciones ya no se mueven juntas.";
    plainMvGvLow: "At {point}, the measurements spread less than usual.", "En {point}, las mediciones se dispersan menos que lo usual.";
    plainMvNextQuiet: "Next: keep adding new points to the chart with these limits.", "Siguiente paso: sigue agregando puntos nuevos a la gráfica con estos límites.";
    plainMvNextAct: "Next: find what was different at those points, such as a tool, a setting, a batch of material or a person, fix it, and chart again.", "Siguiente paso: busca qué fue distinto en esos puntos, como una herramienta, un ajuste, un lote de material o una persona, corrígelo y vuelve a hacer la gráfica.";
    // The details.
    detailsMvT: "T² chart: T² = n(x̄ − μ)′S⁻¹(x̄ − μ) for {count} variables and subgroups of n = {size}.", "Gráfica T²: T² = n(x̄ − μ)′S⁻¹(x̄ − μ) para {count} variables y subgrupos de n = {size}.";
    detailsMvTIndividuals: "For individual observations, the baseline's {m} points give x̄ and S; a baseline point is checked against ((m − 1)²/m)·B(1 − α; p/2, (m − p − 1)/2) = {ucl1} and a later one against p(m + 1)(m − 1)/(m(m − p))·F(1 − α; p, m − p) = {ucl2}, α = {alpha} (Tracy, Young and Mason, 1992).", "Para observaciones individuales, los {m} puntos de la base dan x̄ y S; un punto de la base se revisa contra ((m − 1)²/m)·B(1 − α; p/2, (m − p − 1)/2) = {ucl1} y uno posterior contra p(m + 1)(m − 1)/(m(m − p))·F(1 − α; p, m − p) = {ucl2}, α = {alpha} (Tracy, Young y Mason, 1992).";
    detailsMvTSubgroups: "For subgroups, the baseline's {m} subgroups give the grand mean and S̄, the average of their covariance matrices; a baseline point is checked against p(m − 1)(n − 1)/(mn − m − p + 1)·F(1 − α; p, mn − m − p + 1) = {ucl1} and a later one against the same with m + 1, {ucl2}, α = {alpha} (Montgomery, Introduction to Statistical Quality Control, 11.3).", "Para subgrupos, los {m} subgrupos de la base dan la media general y S̄, el promedio de sus matrices de covarianzas; un punto de la base se revisa contra p(m − 1)(n − 1)/(mn − m − p + 1)·F(1 − α; p, mn − m − p + 1) = {ucl1} y uno posterior contra lo mismo con m + 1, {ucl2}, α = {alpha} (Montgomery, Introduction to Statistical Quality Control, 11.3).";
    detailsMvTKnown: "With μ and Σ given, every point is checked against χ²(1 − α; p) = {ucl2}, α = {alpha}.", "Con μ y Σ dadas, cada punto se revisa contra χ²(1 − α; p) = {ucl2}, α = {alpha}.";
    detailsMvTFromM: "With μ and Σ given as estimated from {m} observations or subgroups, every point is checked against the Phase II limit for m, {ucl2}, α = {alpha}.", "Con μ y Σ dadas como estimadas de {m} observaciones o subgrupos, cada punto se revisa contra el límite de fase II para m, {ucl2}, α = {alpha}.";
    detailsMvTCenter: "The center line, {center}, is the median of the same distribution, a reference only; z of each variable is (x̄ⱼ − μⱼ)/(sⱼ/√n), which shows which variables drive a signal.", "La línea central, {center}, es la mediana de la misma distribución, solo una referencia; la z de cada variable es (x̄ⱼ − μⱼ)/(sⱼ/√n), que muestra qué variables impulsan una señal.";
    detailsMvGv: "Generalized variance chart: each subgroup's |S| for {count} variables in subgroups of n = {size}, against b₁|Σ| ± K√b₂·|Σ| with b₁ = ∏(n − i)/(n − 1)ᵖ = {b1}, b₂ = ∏(n − i)·[∏(n − j + 2) − ∏(n − j)]/(n − 1)²ᵖ = {b2}, K = {k} and |Σ| = {sigma}{source}: LCL {lower} (at least 0), center {center}, UCL {upper} (Montgomery, 11.6). The limits are b₁|Σ| ± K standard deviations of |S|, not probability limits: |S| is skewed, so more than the normal share of points falls past the UCL by chance.", "Gráfica de varianza generalizada: el |S| de cada subgrupo para {count} variables en subgrupos de n = {size}, contra b₁|Σ| ± K√b₂·|Σ| con b₁ = ∏(n − i)/(n − 1)ᵖ = {b1}, b₂ = ∏(n − i)·[∏(n − j + 2) − ∏(n − j)]/(n − 1)²ᵖ = {b2}, K = {k} y |Σ| = {sigma}{source}: LIC {lower} (al menos 0), centro {center}, LSC {upper} (Montgomery, 11.6). Los límites son b₁|Σ| ± K desviaciones estándar de |S|, no límites de probabilidad: |S| es asimétrica, así que más de la parte normal de puntos cae más allá del LSC por azar.";
    detailsMvGvEstimated: ", the baseline's average |S| over b₁", ", el |S| promedio de la base entre b₁";
    detailsMvGvGiven: ", given", ", dada";
    detailsMvMewma: "MEWMA chart: Zᵢ = λ(x̄ᵢ − μ) + (1 − λ)Zᵢ₋₁ from Z₀ = 0 with λ = {lambda}, and T²ᵢ = Zᵢ′Σ_Zᵢ⁻¹Zᵢ with the exact covariance Σ_Zᵢ = λ/(2 − λ)·[1 − (1 − λ)²ⁱ]·Σ/n, against h = {h} (Lowry, Woodall, Champ and Rigdon, Technometrics 34, 1992).", "Gráfica MEWMA: Zᵢ = λ(x̄ᵢ − μ) + (1 − λ)Zᵢ₋₁ desde Z₀ = 0 con λ = {lambda}, y T²ᵢ = Zᵢ′Σ_Zᵢ⁻¹Zᵢ con la covarianza exacta Σ_Zᵢ = λ/(2 − λ)·[1 − (1 − λ)²ⁱ]·Σ/n, contra h = {h} (Lowry, Woodall, Champ y Rigdon, Technometrics 34, 1992).";
    detailsMvMewmaArl: "h gives an in-control average run length of {arl} by Runger and Prabhu's (1996) Markov chain on ‖Z‖² with the asymptotic covariance, solved by Nyström's method with 48 Gauss-Legendre nodes; the exact covariance makes the first points as sensitive as later ones, so the run length in control is a little shorter.", "h da una longitud promedio de racha bajo control de {arl} por la cadena de Markov de Runger y Prabhu (1996) sobre ‖Z‖² con la covarianza asintótica, resuelta por el método de Nyström con 48 nodos de Gauss-Legendre; la covarianza exacta hace a los primeros puntos tan sensibles como los posteriores, así que la racha bajo control es un poco más corta.";
    detailsMvMewmaCenter: "μ and Σ are {source}; the center line, {center}, is the median of χ²(p), a reference only; z of each variable is Zⱼ over its standard deviation.", "μ y Σ son {source}; la línea central, {center}, es la mediana de χ²(p), solo una referencia; la z de cada variable es Zⱼ entre su desviación estándar.";
    detailsMvSourceGiven: "given", "dadas";
    detailsMvSourceEstimated: "estimated from the first {m} observations or subgroups", "estimadas de las primeras {m} observaciones o subgrupos";
    detailsMvCount: "Only test 1, a point past a limit, applies: {count} of {points} points.", "Solo aplica la prueba 1, un punto más allá de un límite: {count} de {points} puntos.";
}

fn label(meta: &Value, i: usize) -> String {
    meta["labels"].get(i).and_then(Value::as_str).map_or_else(|| (i + 1).to_string(), str::to_owned)
}

fn list_of(meta: &Value, points: &[usize]) -> Value {
    let names: Vec<String> = points.iter().take(10).map(|&i| label(meta, i)).collect();
    if points.len() > 10 {
        m("mvListMore", &[("list", json!(names.join(", "))), ("more", num("count", (points.len() - 10) as f64))])
    } else {
        json!(names.join(", "))
    }
}

fn signals(value: &Value) -> Vec<usize> {
    value["signals"].as_array().map(|a| a.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let s = signals(value);
    vec![if s.is_empty() { p("mvReadNone") } else { m("mvReadSignals", &[("list", list_of(meta, &s))]) }]
}

/// The names joined for a sentence.
fn names_of(meta: &Value) -> Value {
    let names: Vec<&str> = meta["names"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    json!(names.join(", "))
}

pub fn multivariate_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let chart = meta["chart"].as_str().unwrap_or("");
    let names: Vec<String> = meta["names"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
    let f = |key: &str| value[key].as_f64().unwrap_or(f64::NAN);
    let stat = |x: f64| num("stat", x);
    let count = |n: usize| num("count", n as f64);
    let s = signals(value);
    let observed = value["values"].as_array().map_or(0, |a| a.iter().filter(|v| v.is_number()).count());
    let size = meta["size"].as_u64().unwrap_or(1) as usize;
    let given = value["given"] == json!(true);
    let base = value["baselineCount"].as_u64().unwrap_or(0) as usize;
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The largest standardized departure at a point.
    let which = |i: usize| -> Option<Value> {
        let parts = value["parts"][i].as_array()?;
        let (j, z) =
            parts.iter().enumerate().filter_map(|(j, z)| z.as_f64().map(|z| (j, z))).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))?;
        Some(m(
            "plainMvWhich",
            &[
                ("point", json!(label(meta, i))),
                ("name", json!(names.get(j).cloned().unwrap_or_default())),
                ("z", stat(z.abs())),
                ("dir", p(if z > 0.0 { "plainMvAbove" } else { "plainMvBelow" })),
            ],
        ))
    };
    let mut intro = Vec::new();
    match chart {
        "t-squared" => {
            intro.push(m("plainMvT", &[("names", names_of(meta)), ("count", count(names.len()))]));
            intro.push(p("plainMvTWhy"));
            if size > 1 {
                intro.push(p("plainMvGroups"));
            }
            plain.push(join(intro));
            let ucl2 = f("phase2");
            let mut lines = Vec::new();
            match value["phase1"].as_f64() {
                Some(ucl1) if base < observed => {
                    lines.push(m("plainMvTLimit", &[("ucl", stat(ucl1)), ("center", stat(f("center")))]));
                    lines.push(m("plainMvTPhase2", &[("m", count(base)), ("ucl1", stat(ucl1)), ("ucl2", stat(ucl2))]));
                }
                Some(ucl1) => lines.push(m("plainMvTLimit", &[("ucl", stat(ucl1)), ("center", stat(f("center")))])),
                None => {
                    lines.push(m("plainMvTLimit", &[("ucl", stat(ucl2)), ("center", stat(f("center")))]));
                    lines.push(p("plainMvTGiven"));
                }
            }
            plain.push(join(lines));
        }
        "generalized-variance" => {
            plain.push(m("plainMvGv", &[("names", names_of(meta))]));
            plain.push(m(
                "plainMvGvLimits",
                &[
                    ("lower", stat(f("lower"))),
                    ("upper", stat(value["limits"][0].as_f64().unwrap_or(f64::NAN))),
                    ("center", stat(f("center"))),
                ],
            ));
        }
        _ => {
            intro.push(m("plainMvMewma", &[("names", names_of(meta)), ("lambda", num("number", f("lambda")))]));
            if size > 1 {
                intro.push(p("plainMvGroups"));
            }
            intro.push(if value["hGiven"] == json!(true) {
                m("plainMvMewmaLimitGiven", &[("h", stat(f("h")))])
            } else {
                m("plainMvMewmaLimitArl", &[("h", stat(f("h"))), ("arl", num("number", f("arl")))])
            });
            plain.push(join(intro));
        }
    }
    if s.is_empty() {
        plain.push(join(vec![p("plainMvNone"), p("plainMvNextQuiet")]));
    } else {
        let mut said = vec![if s.len() == 1 {
            m("plainMvSignalOne", &[("points", count(observed)), ("list", list_of(meta, &s))])
        } else {
            m("plainMvSignals", &[("count", count(s.len())), ("points", count(observed)), ("list", list_of(meta, &s))])
        }];
        if chart == "mewma" {
            said.push(m("plainMvMewmaFirst", &[("first", json!(label(meta, s[0])))]));
        }
        for &i in s.iter().take(3) {
            if chart == "generalized-variance" {
                let high = value["values"][i].as_f64().unwrap_or(0.0) > f("center");
                said.push(m(if high { "plainMvGvHigh" } else { "plainMvGvLow" }, &[("point", json!(label(meta, i)))]));
            } else if let Some(text) = which(i) {
                said.push(text);
            }
        }
        said.push(p("plainMvNextAct"));
        plain.push(join(said));
    }

    // The details.
    let alpha = num("number", f("alpha"));
    match chart {
        "t-squared" => {
            details.push(m("detailsMvT", &[("count", count(names.len())), ("size", count(size))]));
            let ucl2 = stat(f("phase2"));
            details.push(match value["phase1"].as_f64() {
                Some(ucl1) => m(
                    if size == 1 { "detailsMvTIndividuals" } else { "detailsMvTSubgroups" },
                    &[("m", count(base)), ("ucl1", stat(ucl1)), ("ucl2", ucl2), ("alpha", alpha)],
                ),
                None if base > 0 => m("detailsMvTFromM", &[("m", count(base)), ("ucl2", ucl2), ("alpha", alpha)]),
                None => m("detailsMvTKnown", &[("ucl2", ucl2), ("alpha", alpha)]),
            });
            details.push(m("detailsMvTCenter", &[("center", stat(f("center")))]));
        }
        "generalized-variance" => {
            details.push(m(
                "detailsMvGv",
                &[
                    ("count", count(names.len())),
                    ("size", count(size)),
                    ("b1", stat(f("b1"))),
                    ("b2", stat(f("b2"))),
                    ("k", num("number", f("k"))),
                    ("sigma", stat(f("sigma"))),
                    ("source", p(if given { "detailsMvGvGiven" } else { "detailsMvGvEstimated" })),
                    ("lower", stat(f("lower"))),
                    ("center", stat(f("center"))),
                    ("upper", stat(value["limits"][0].as_f64().unwrap_or(f64::NAN))),
                ],
            ));
        }
        _ => {
            details.push(m("detailsMvMewma", &[("lambda", num("number", f("lambda"))), ("h", stat(f("h")))]));
            if value["hGiven"] != json!(true) {
                details.push(m("detailsMvMewmaArl", &[("arl", num("number", f("arl")))]));
            }
            details.push(m(
                "detailsMvMewmaCenter",
                &[
                    ("source", if given { p("detailsMvSourceGiven") } else { m("detailsMvSourceEstimated", &[("m", count(base))]) }),
                    ("center", stat(f("center"))),
                ],
            ));
        }
    }
    details.push(m("detailsMvCount", &[("count", count(s.len())), ("points", count(observed))]));
    (plain, details)
}
