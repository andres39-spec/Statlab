//! The words that accelerated life testing, regression with life data and probit analysis share
//! (P11): their tables, plots and readings, and the parts of their two explanations that say the
//! same thing in each.

use serde_json::{Value, json};

use super::{chance, cutoff, m, num, p, p_value};

/// The level the checks are read at.
pub const ALPHA: f64 = 0.05;

words! {
    // The tables.
    lstName: "{name}", "{name}";
    lstUnits: "Units", "Unidades";
    lstFailed: "Failed", "Fallaron";
    lstBetween: "Of those, seen failed only at a look", "De ellas, vistas fallar solo en una revisión";
    lstRunning: "Still running", "Siguen funcionando";
    lstLongest: "Longest time", "Tiempo más largo";
    lstTerm: "Term", "Término";
    lstCoef: "Coefficient", "Coeficiente";
    lstSe: "SE", "EE";
    lstZ: "Z", "Z";
    lstP: "P", "P";
    lstLower: "{level}% lower", "{level} % inferior";
    lstUpper: "{level}% upper", "{level} % superior";
    lstEstimate: "Estimate", "Estimación";
    lstParameter: "Parameter", "Parámetro";
    lstShape: "Shape", "Forma";
    lstScale: "Scale", "Escala";
    lstLocation: "Location", "Ubicación";
    lstFixedAt: "{name} (given)", "{name} (dada)";
    lstConstant: "Constant", "Constante";
    lstCheck: "Check", "Revisión";
    lstDf: "DF", "GL";
    lstChi: "Chi-square", "Chi-cuadrada";
    lstChecksCaption: "Checks of the model (likelihood ratios)", "Revisiones del modelo (razones de verosimilitud)";
    lstPercentCol: "Percent failed", "Porcentaje que falla";
    lstLife: "Time", "Tiempo";
    lstSurvival: "Chance of lasting", "Probabilidad de durar";
    lstFitCaption: "Fit", "Ajuste";
    lstLogLikelihood: "Log-likelihood", "Log-verosimilitud";
    lstAic: "AIC", "AIC";
    lstDistribution: "Distribution", "Distribución";
    // The distributions.
    lstWeibull: "Weibull", "Weibull";
    lstExponential: "exponential", "exponencial";
    lstLognormal: "lognormal", "lognormal";
    lstLoglogistic: "loglogistic", "loglogística";
    lstNormal: "normal", "normal";
    lstLogistic: "logistic", "logística";
    lstSmallest: "smallest extreme value", "de valor extremo mínimo";
    lstLargest: "largest extreme value", "de valor extremo máximo";
    // The plots.
    lstPercent: "Percent", "Porcentaje";
    lstModel: "Model", "Modelo";
    lstResiduals: "Failures", "Fallas";
    lstStandardizedTitle: "Probability plot of the standardized residuals", "Gráfica de probabilidad de los residuos estandarizados";
    lstStandardized: "Standardized residual", "Residuo estandarizado";
    lstStandardizedKey: "Each failure's distance from the time the model expects of it, in units of the model's spread. Points along the line mean that the distribution chosen fits once each unit's conditions are allowed for; a bend away from it means that another distribution may fit better.", "La distancia de cada falla al tiempo que el modelo espera de ella, en unidades de la dispersión del modelo. Los puntos sobre la recta indican que la distribución elegida ajusta una vez descontadas las condiciones de cada unidad; una curva que se aparta de ella indica que otra distribución puede ajustar mejor.";
    lstCoxSnellTitle: "Probability plot of the Cox-Snell residuals", "Gráfica de probabilidad de los residuos de Cox-Snell";
    lstCoxSnell: "Cox-Snell residual", "Residuo de Cox-Snell";
    lstCoxSnellKey: "Each failure's cumulative hazard by the model, −ln S(t). If the model is right these follow an exponential distribution of mean 1, the line drawn; points off its upper end are units that lasted far longer than the model allows them.", "El riesgo acumulado de cada falla según el modelo, −ln S(t). Si el modelo es correcto, siguen una distribución exponencial de media 1, la recta dibujada; los puntos fuera de su extremo superior son unidades que duraron mucho más de lo que el modelo les concede.";
    // Plain words.
    plainLstUnits: "Every time below is in the units of {times}.", "Todos los tiempos que siguen están en las unidades de {times}.";
    plainLstAt: "{name} at {value}", "{name} en {value}";
    plainLstSpan: "{name} from {low} to {high}", "{name} de {low} a {high}";
    plainLstFailedAll: "All of them failed.", "Todas fallaron.";
    plainLstFailedOne: "One of them failed, and the other {running} were still working when last seen.", "Una de ellas falló, y las otras {running} seguían funcionando la última vez que se vieron.";
    plainLstFailedOneLeft: "{failed} of them failed, and one was still working when last seen.", "{failed} de ellas fallaron, y una seguía funcionando la última vez que se vio.";
    plainLstFailed: "{failed} of them failed, and the other {running} were still working when last seen.", "{failed} de ellas fallaron, y las otras {running} seguían funcionando la última vez que se vieron.";
    plainLstRunningCount: "Units still working are not wasted: each says that its life is longer than the time it was watched, and StatLab counts it that way.", "Las unidades que siguen funcionando no se desperdician: cada una dice que su vida es más larga que el tiempo que se la observó, y StatLab la cuenta así.";
    plainLstFew: "So few failures say little: the ranges below are wide, and one more failure could move every number.", "Tan pocas fallas dicen poco: los rangos que siguen son anchos, y una falla más podría mover todos los números.";
    plainLstOfUnits: "{share} units", "{share} unidades";
    plainLstTwo: "{first} to have failed by {early}, and {second} by {late}", "que {first} hayan fallado al llegar a {early}, y {second} al llegar a {late}";
    plainLstOne: "{first} to have failed by {early}", "que {first} hayan fallado al llegar a {early}";
    plainLstRange: "The first of those numbers is not exact: the data leave room for anything from {low} to {high}, and ranges worked out this way hold the true value in {share} studies like this one.", "El primero de esos números no es exacto: los datos dejan lugar para cualquier valor de {low} a {high}, y los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainLstRangeOne: "That number is not exact: the data leave room for anything from {low} to {high}, and ranges worked out this way hold the true value in {share} studies like this one.", "Ese número no es exacto: los datos dejan lugar para cualquier valor de {low} a {high}, y los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainLstRangeNone: "The data are too few to say how far off that number could be.", "Los datos son muy pocos para decir qué tan lejos puede estar ese número.";
    plainLstLast: "About {count} of every {total} units would still be working at {time} (between {low} and {high}).", "Unas {count} de cada {total} unidades seguirían funcionando al llegar a {time} (entre {low} y {high}).";
    plainLstLastAll: "Nearly every unit would still be working at {time}.", "Casi todas las unidades seguirían funcionando al llegar a {time}.";
    plainLstLastNone: "Hardly any unit would still be working at {time}.", "Casi ninguna unidad seguiría funcionando al llegar a {time}.";
    plainLstHowSure: "How sure is that? If {nothing}, the chance of a difference at least this large from luck alone (the p-value) would be {p}: luck would give it {chance}.", "¿Qué tan seguro es eso? Si {nothing}, la probabilidad de ver una diferencia al menos así de grande solo por azar (el valor p) sería {p}: el azar la daría {chance}.";
    plainLstRare: "That is rarer than the usual cutoff of {cutoff}, so luck is a poor explanation.", "Eso es más raro que el umbral usual de {cutoff}, así que el azar no lo explica bien.";
    plainLstNotRare: "That is not rarer than the usual cutoff of {cutoff}, so luck alone could explain it.", "Eso no es más raro que el umbral usual de {cutoff}, así que el azar solo podría explicarlo.";
    // The details.
    detailsLstUnits: "{units} units: {exact} failed at a known time, {right} still running (right-censored)", "{units} unidades: {exact} fallaron en un tiempo conocido, {right} siguen funcionando (censuradas por la derecha)";
    detailsLstUnitsBetween: "{units} units: {exact} failed at a known time, {right} still running (right-censored), {left} failed before the first look (left-censored) and {interval} between two looks (interval-censored)", "{units} unidades: {exact} fallaron en un tiempo conocido, {right} siguen funcionando (censuradas por la derecha), {left} fallaron antes de la primera revisión (censuradas por la izquierda) y {interval} entre dos revisiones (censuradas por intervalo)";
    detailsLstScaleFree: "The {parameter} is one for all the conditions, {value} (SE {se}, {level}% interval {lower} to {upper}).", "La {parameter} es una sola para todas las condiciones, {value} (EE {se}, intervalo de {level} % de {lower} a {upper}).";
    detailsLstScaleGiven: "The {parameter} was given, {value}, and held there: the intervals take it as known.", "La {parameter} se dio, {value}, y se mantuvo ahí: los intervalos la toman como conocida.";
    detailsLstScaleOne: "The exponential distribution holds the scale of ln T at σ = 1: the chance of failing in the next hour does not change with age.", "La distribución exponencial mantiene la escala de ln T en σ = 1: la probabilidad de fallar en la hora siguiente no cambia con la edad.";
    detailsLstShapeWord: "shape", "forma";
    detailsLstScaleWord: "scale", "escala";
    detailsLstIntervals: "Intervals are normal approximations from the inverse of the observed information: on the coefficients themselves, on the logarithm of the shape or scale and of a time, and on z = (y − μ)/σ for a chance, so that each stays in its range. With few failures they are rougher than likelihood intervals.", "Los intervalos son aproximaciones normales a partir de la inversa de la información observada: sobre los coeficientes mismos, sobre el logaritmo de la forma o escala y de un tiempo, y sobre z = (y − μ)/σ para una probabilidad, para que cada uno quede en su rango. Con pocas fallas son más burdos que los intervalos de verosimilitud.";
    detailsLstIntervalsPlain: "Intervals are normal approximations from the inverse of the observed information: on the coefficients and times themselves, on the logarithm of the scale, and on z = (t − μ)/σ for a chance. With few failures they are rougher than likelihood intervals.", "Los intervalos son aproximaciones normales a partir de la inversa de la información observada: sobre los coeficientes y los tiempos mismos, sobre el logaritmo de la escala, y sobre z = (t − μ)/σ para una probabilidad. Con pocas fallas son más burdos que los intervalos de verosimilitud.";
    detailsLstNumerics: "The maximum is found by Newton's method in double-double arithmetic and accepted only where the gradient vanishes to rounding and the information is positive definite.", "El máximo se encuentra por el método de Newton en aritmética de doble-doble precisión y se acepta solo donde el gradiente se anula salvo redondeo y la información es definida positiva.";
    // The glossary.
    lstCensoredTerm: "Censored", "Censurado";
    glossaryLstCensored: "A unit whose life is known only to be longer than its time so far (right-censored: it was still running), shorter than its first look (left-censored) or between two looks (interval-censored). Leaving such units out, or counting them as failures, would make the product look worse than it is.", "Una unidad de la que solo se sabe que su vida es más larga que su tiempo hasta ahora (censurada por la derecha: seguía funcionando), más corta que su primera revisión (por la izquierda) o entre dos revisiones (por intervalo). Dejar fuera esas unidades, o contarlas como fallas, haría ver el producto peor de lo que es.";
    lstShapeTerm: "Shape", "Forma";
    glossaryLstShape: "The Weibull's slope: below 1 units fail less often as they age, at 1 age makes no difference, and above 1 they wear out.", "La pendiente de la Weibull: por debajo de 1 las unidades fallan menos al envejecer, en 1 la edad no importa, y por encima de 1 se desgastan.";
    lstPercentileTerm: "Time by which a percent fails", "Tiempo al que falla un porcentaje";
    glossaryLstPercentile: "The time by which that percent of units has failed: the 10% time is often called the B10 life, and the 50% time is the median life.", "El tiempo al que ha fallado ese porcentaje de unidades: el de 10 % suele llamarse vida B10, y el de 50 % es la vida mediana.";
    lstLikelihoodTerm: "Likelihood ratio", "Razón de verosimilitud";
    glossaryLstLikelihood: "Compares how probable the data are under two models, one a special case of the other: twice the difference of their log-likelihoods follows a chi-square distribution when the simpler one is right.", "Compara qué tan probables son los datos con dos modelos, uno de ellos un caso especial del otro: el doble de la diferencia de sus log-verosimilitudes sigue una distribución chi-cuadrada cuando el más simple es correcto.";
}

/// A number of the result, or NaN.
pub fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// A number of the result as plain words and readings show it.
pub fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

/// How many of the units failed and how many still ran, with what the latter count for.
pub fn how_many(counts: &Value) -> Vec<Value> {
    let (failed, running) = (f(&counts["failures"]), f(&counts["right"]));
    let values = [("failed", num("count", failed)), ("running", num("count", running))];
    let mut said = vec![if running == 0.0 {
        p("plainLstFailedAll")
    } else if failed == 1.0 {
        m("plainLstFailedOne", &values)
    } else if running == 1.0 {
        m("plainLstFailedOneLeft", &values)
    } else {
        m("plainLstFailed", &values)
    }];
    if running > 0.0 {
        said.push(p("plainLstRunningCount"));
    }
    if failed < 5.0 {
        said.push(p("plainLstFew"));
    }
    said
}

/// The places in a list of percents that plain words tell: the one nearest 10, and 50 if it is
/// there too.
pub fn told(percents: &[f64]) -> Vec<usize> {
    let apart = |p: f64| (p.ln() - 10f64.ln()).abs();
    let Some(early) = (0..percents.len()).min_by(|&a, &b| apart(percents[a]).total_cmp(&apart(percents[b]))) else { return Vec::new() };
    let half = percents.iter().position(|&p| p == 50.0).filter(|&k| k != early && percents[early] < 50.0);
    [Some(early), half].into_iter().flatten().collect()
}

/// A percent as units of every hundred, thousand and so on.
fn units_of(percent: f64) -> Value {
    m("plainLstOfUnits", &[("share", super::share(percent / 100.0))])
}

/// The clause that tells when units fail ("10 of every 100 units to have failed by 5822.39 …") and
/// how sure it is; none when no percent was asked for or no time came out.
pub fn times_told(percents: &[f64], percentiles: &Value, level: f64) -> Option<(Value, Value)> {
    let places: Vec<usize> = told(percents).into_iter().filter(|&k| f(&percentiles[k]["estimate"]).is_finite()).collect();
    let &early = places.first()?;
    let at = &percentiles[early];
    let mut values = vec![("first", units_of(percents[early])), ("early", sig(&at["estimate"]))];
    let clause = match places.get(1) {
        Some(&late) => {
            values.extend([("second", units_of(percents[late])), ("late", sig(&percentiles[late]["estimate"]))]);
            m("plainLstTwo", &values)
        }
        None => m("plainLstOne", &values),
    };
    let sure = if f(&at["lower"]).is_finite() && f(&at["upper"]).is_finite() {
        m(
            if places.len() > 1 { "plainLstRange" } else { "plainLstRangeOne" },
            &[("low", sig(&at["lower"])), ("high", sig(&at["upper"])), ("share", super::share(level))],
        )
    } else {
        p("plainLstRangeNone")
    };
    Some((clause, sure))
}

/// A share of units with its range as whole counts: `count`, `low` and `high` of every `total`, a
/// hundred, or a thousand where a hundred would round the share to none or all of them.
pub fn counts_of(share: &Value) -> [(&'static str, Value); 4] {
    let estimate = f(&share["estimate"]);
    let out_of = if (0.005..0.995).contains(&estimate) { 100.0 } else { 1000.0 };
    let of = |key: &str| num("count", (out_of * f(&share[key])).round().clamp(0.0, out_of));
    [("count", of("estimate")), ("low", of("lower")), ("high", of("upper")), ("total", super::every(out_of))]
}

/// How many of every hundred units still work at a time.
pub fn lasting(time: f64, chances: &Value) -> Option<Value> {
    let survival = &chances["survival"];
    let share = f(&survival["estimate"]);
    if !share.is_finite() {
        return None;
    }
    let time = num("sig6", time);
    Some(if share > 0.9995 {
        m("plainLstLastAll", &[("time", time)])
    } else if share < 0.0005 {
        m("plainLstLastNone", &[("time", time)])
    } else {
        let mut values = vec![("time", time)];
        values.extend(counts_of(survival));
        m("plainLstLast", &values)
    })
}

/// How sure a finding is: its p-value as an everyday chance, against the usual cutoff.
pub fn how_sure(nothing: Value, value: f64) -> Vec<Value> {
    vec![
        m("plainLstHowSure", &[("nothing", nothing), ("p", p_value(value)), ("chance", chance(value))]),
        m(if value < ALPHA { "plainLstRare" } else { "plainLstNotRare" }, &[("cutoff", cutoff(ALPHA))]),
    ]
}

/// The units for The details, by how each life is known.
pub fn units_detail(counts: &Value) -> Value {
    let count = |key: &str| num("count", f(&counts[key]));
    let values = [
        ("units", count("units")),
        ("exact", count("exact")),
        ("right", count("right")),
        ("left", count("left")),
        ("interval", count("interval")),
    ];
    let between = f(&counts["left"]) + f(&counts["interval"]) > 0.0;
    m(if between { "detailsLstUnitsBetween" } else { "detailsLstUnits" }, if between { &values } else { &values[..3] })
}

/// The shape or scale for The details: estimated, given, or the exponential's.
pub fn spread_detail(meta: &Value, value: &Value) -> Value {
    let spread = &value["spread"];
    if !spread.is_object() {
        return p("detailsLstScaleOne");
    }
    let parameter = p(if spread["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" });
    if spread["fixed"].as_bool() == Some(true) {
        return m("detailsLstScaleGiven", &[("parameter", parameter), ("value", sig(&spread["estimate"]))]);
    }
    m(
        "detailsLstScaleFree",
        &[
            ("parameter", parameter),
            ("value", sig(&spread["estimate"])),
            ("se", num("sig4", f(&spread["se"]))),
            ("level", num("number", f(&meta["level"]))),
            ("lower", sig(&spread["lower"])),
            ("upper", sig(&spread["upper"])),
        ],
    )
}

/// The numbers of a list.
pub fn list_of(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().map(f).collect()
}

/// A text of the meta.
pub fn text(value: &Value) -> Value {
    json!(value.as_str().unwrap_or_default())
}
