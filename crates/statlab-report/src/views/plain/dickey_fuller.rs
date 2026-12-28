//! In plain words and The details for the augmented Dickey-Fuller test (P11), with the words of its
//! tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, join, m, num, p, p_shown};

words! {
    // Tables.
    dfTest: "Augmented Dickey-Fuller test", "Prueba de Dickey-Fuller aumentada";
    dfItem: "Item", "Elemento";
    dfValue: "Value", "Valor";
    dfTau: "Test statistic, τ", "Estadístico de prueba, τ";
    dfP: "Approximate p-value", "Valor p aproximado";
    dfPLess: "Approximate p-value, below", "Valor p aproximado, menor que";
    dfPMore: "Approximate p-value, above", "Valor p aproximado, mayor que";
    dfLags: "Lagged changes, k", "Cambios rezagados, k";
    dfUsed: "Rows used", "Filas usadas";
    dfSigma: "Standard deviation of the residuals", "Desviación estándar de los residuos";
    dfCritical: "Critical values (MacKinnon, 2010)", "Valores críticos (MacKinnon, 2010)";
    dfLevel: "Significance level", "Nivel de significancia";
    dfCriticalValue: "Critical value", "Valor crítico";
    dfVerdict: "Unit root", "Raíz unitaria";
    dfRejected: "Rejected", "Rechazada";
    dfNotRejected: "Not rejected", "No rechazada";
    dfRegression: "Regression of each change", "Regresión de cada cambio";
    dfTerm: "Term", "Término";
    dfConstant: "Constant", "Constante";
    dfTrend: "Time", "Tiempo";
    dfSquare: "Time²", "Tiempo²";
    dfLevelTerm: "Previous value", "Valor anterior";
    dfChangeTerm: "Change {lag} back", "Cambio {lag} atrás";
    dfTried: "Numbers of lagged changes tried", "Números de cambios rezagados probados";
    dfLagsHead: "k", "k";
    dfRows: "Rows", "Filas";
    dfTauHead: "τ", "τ";
    dfLastT: "Last change's T", "T del último cambio";
    // Charts.
    dfSeries0: "{name}", "{name}";
    dfSeries1: "{name}, differenced once", "{name}, diferenciada una vez";
    dfSeries2: "{name}, differenced twice", "{name}, diferenciada dos veces";
    dfSeries3: "{name}, differenced three times", "{name}, diferenciada tres veces";
    dfSeriesKey: "The series tested, in time order: one that wanders has no level it returns to.", "La serie probada, en orden temporal: una que deambula no tiene un nivel al que vuelva.";
    dfChangesKey: "Its change from each value to the next: what one more difference would leave.", "Su cambio de cada valor al siguiente: lo que dejaría una diferencia más.";
    dfAcfTitle: "Autocorrelation: {name}", "Autocorrelación: {name}";
    dfPacfTitle: "Partial autocorrelation: {name}", "Autocorrelación parcial: {name}";
    // Glossary.
    dfTermRoot: "Unit root", "Raíz unitaria";
    dfTermTau: "τ (tau)", "τ (tau)";
    dfTermCritical: "Critical value", "Valor crítico";
    dfTermLags: "Lagged changes", "Cambios rezagados";
    glossaryDfRoot: "what makes a series wander: each value starts from the last one, and a shock never fades.", "lo que hace que una serie deambule: cada valor parte del anterior y un choque nunca se desvanece.";
    glossaryDfTau: "how many standard errors the pull back toward the usual level lies from none; more negative is a stronger pull.", "a cuántos errores estándar de cero está el regreso hacia el nivel usual; más negativo es un regreso más fuerte.";
    glossaryDfCritical: "the τ a wandering series falls below only as often as the significance level says.", "el τ por debajo del cual una serie que deambula cae solo tan a menudo como dice el nivel de significancia.";
    glossaryDfLags: "earlier changes added to the regression so that what is left holds no pattern.", "cambios anteriores que se agregan a la regresión para que lo que quede no guarde un patrón.";
    // Readings.
    dfReadYes: "τ = {tau} falls below the critical value {critical} at the {alpha} level: a unit root is rejected, and no further difference is called for.", "τ = {tau} cae por debajo del valor crítico {critical} al nivel de {alpha}: se rechaza una raíz unitaria y no hace falta otra diferencia.";
    dfReadNo: "τ = {tau} does not fall below the critical value {critical} at the {alpha} level: a unit root cannot be ruled out, so take a difference and test again.", "τ = {tau} no cae por debajo del valor crítico {critical} al nivel de {alpha}: no se puede descartar una raíz unitaria, así que toma una diferencia y prueba de nuevo.";
    dfReadYesP: "The approximate p-value, {p}, is below {alpha}: a unit root is rejected, and no further difference is called for.", "El valor p aproximado, {p}, es menor que {alpha}: se rechaza una raíz unitaria y no hace falta otra diferencia.";
    dfReadNoP: "The approximate p-value, {p}, is not below {alpha}: a unit root cannot be ruled out, so take a difference and test again.", "El valor p aproximado, {p}, no es menor que {alpha}: no se puede descartar una raíz unitaria, así que toma una diferencia y prueba de nuevo.";
    dfReadYesLimit: "τ = {tau} falls below the critical value {critical} at {level}, a stricter level than {alpha}: a unit root is rejected, and no further difference is called for.", "τ = {tau} cae por debajo del valor crítico {critical} al {level}, un nivel más estricto que {alpha}: se rechaza una raíz unitaria y no hace falta otra diferencia.";
    dfReadNoLimit: "τ = {tau} does not fall below the critical value {critical} even at {level}, a looser level than {alpha}: a unit root cannot be ruled out, so take a difference and test again.", "τ = {tau} no cae por debajo del valor crítico {critical} ni siquiera al {level}, un nivel menos estricto que {alpha}: no se puede descartar una raíz unitaria, así que toma una diferencia y prueba de nuevo.";
    dfReadSplit: "The verdict depends on the number of lagged changes: it comes out the other way for {count} of the {total} tried.", "El veredicto depende del número de cambios rezagados: sale al revés con {count} de los {total} probados.";

    // In plain words.
    plainDfHomeNone: "zero", "cero";
    plainDfHomeConstant: "one usual level", "un nivel usual";
    plainDfHomeTrend: "a straight line that climbs or falls", "una recta que sube o baja";
    plainDfHomeQuadratic: "one smooth curve", "una curva suave";
    plainDfQuestion: "Does {name} drift like a cork on the water, starting afresh from wherever it got to, or does it keep being pulled back to {home}, like a boat on its anchor? The answer decides whether a forecast should work with the values themselves or with their changes from one to the next. This looks at {n} values in time order.", "¿{name} va a la deriva como un corcho en el agua, partiendo cada vez de donde quedó, o algo la jala de vuelta a {home}, como un barco a su ancla? La respuesta decide si un pronóstico debe trabajar con los valores mismos o con sus cambios de uno al siguiente. Esto revisa {n} valores en orden temporal.";
    plainDfChanges: "What is looked at here is the change from each value to the next, not the values themselves.", "Lo que se revisa aquí es el cambio de cada valor al siguiente, no los valores mismos.";
    plainDfChangesTwice: "What is looked at here is how the changes themselves change from one value to the next, not the values.", "Lo que se revisa aquí es cómo cambian los propios cambios de un valor al siguiente, no los valores.";
    plainDfYes: "The data give good reason to conclude that it is pulled back to {home}. A series that only drifts would look this firmly anchored {chance}.", "Los datos dan buenas razones para concluir que algo la jala de vuelta a {home}. Una serie que solo va a la deriva se vería así de anclada {chance}.";
    plainDfNo: "The data cannot rule out that it drifts: a series that only drifts would look at least this anchored {chance}. That is not proof that it drifts, since a series that is pulled back very slowly looks much the same.", "Los datos no pueden descartar que vaya a la deriva: una serie que solo va a la deriva se vería al menos así de anclada {chance}. Eso no prueba que vaya a la deriva, pues una serie que vuelve muy despacio se ve casi igual.";
    plainDfYesLimit: "The data give good reason to conclude that it is pulled back to {home}: it looks more firmly anchored than the limit worked out for a series of this length, which one that only drifts would pass no more than {rate} times in 100.", "Los datos dan buenas razones para concluir que algo la jala de vuelta a {home}: se ve más anclada que el límite calculado para una serie de este largo, que una que solo va a la deriva pasaría no más de {rate} veces en 100.";
    plainDfNoLimit: "The data cannot rule out that it drifts: it looks anchored, but not past the limit worked out for a series of this length, which even one that only drifts would pass {rate} times in 100. That is not proof that it drifts, since a series that is pulled back very slowly looks much the same.", "Los datos no pueden descartar que vaya a la deriva: se ve anclada, pero no pasa el límite calculado para una serie de este largo, que incluso una que solo va a la deriva pasaría {rate} veces en 100. Eso no prueba que vaya a la deriva, pues una serie que vuelve muy despacio se ve casi igual.";
    plainDfAway: "Here the values even tend to move further from {home} once they leave it.", "Aquí los valores incluso tienden a alejarse más de {home} una vez que se apartan.";
    plainDfFew: "With only {n} values it is hard to tell the two apart; a longer record would settle it better.", "Con solo {n} valores es difícil distinguir una cosa de la otra; un registro más largo lo resolvería mejor.";
    plainDfSplit: "Take the answer as a leaning rather than a settled matter: worked with other numbers of past changes, it comes out the other way in {count} of {total} tries.", "Toma la respuesta como una inclinación y no como algo resuelto: calculada con otros números de cambios pasados, sale al revés en {count} de {total} intentos.";
    plainDfSeason: "This looks only at drifting from one value to the next. A pattern that repeats every week or every year can call for comparing each value with the same time a cycle before, which it does not check.", "Esto solo revisa si va a la deriva de un valor al siguiente. Un patrón que se repite cada semana o cada año puede pedir comparar cada valor con el mismo momento de un ciclo antes, y eso no se revisa aquí.";
    plainDfNextYes: "Next: fit a model such as ARIMA to the values as they are, with no differences.", "Siguiente: ajusta un modelo como ARIMA a los valores tal como están, sin diferencias.";
    plainDfNextYesLine: "Next: take that line or curve out first, for example with Trend analysis, and model what is left; there is no need for differences.", "Siguiente: quita primero esa recta o curva, por ejemplo con Análisis de tendencia, y modela lo que quede; no hacen falta diferencias.";
    plainDfNextYesDiff: "Next: fit a model such as ARIMA with {d} for its differences; one more is not needed.", "Siguiente: ajusta un modelo como ARIMA con {d} en sus diferencias; no hace falta una más.";
    plainDfNextNo: "Next: work with the change from each value to the next. Run this again with {d} for the differences taken first; if it then says the series is pulled back, that many is enough for a model such as ARIMA.", "Siguiente: trabaja con el cambio de cada valor al siguiente. Corre esto de nuevo con {d} en las diferencias previas; si entonces dice que algo la jala de vuelta, con esas basta para un modelo como ARIMA.";
    plainDfNextNoMore: "Next: more than two rounds of changes is seldom wise; look at the plot for a jump, a bend or a change of pace that explains why the series does not settle.", "Siguiente: más de dos rondas de cambios rara vez conviene; busca en la gráfica un salto, una curva o un cambio de ritmo que explique por qué la serie no se asienta.";

    // The details.
    detailsDfModelNone: "Δyₜ = γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ, with no constant, by least squares on {used} rows with k = {k} (Dickey and Fuller, Journal of the American Statistical Association 74, 1979; Said and Dickey, Biometrika 71, 1984).", "Δyₜ = γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ, sin constante, por mínimos cuadrados sobre {used} filas con k = {k} (Dickey y Fuller, Journal of the American Statistical Association 74, 1979; Said y Dickey, Biometrika 71, 1984).";
    detailsDfModelConstant: "Δyₜ = α + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ by least squares on {used} rows with k = {k} (Dickey and Fuller, Journal of the American Statistical Association 74, 1979; Said and Dickey, Biometrika 71, 1984).", "Δyₜ = α + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ por mínimos cuadrados sobre {used} filas con k = {k} (Dickey y Fuller, Journal of the American Statistical Association 74, 1979; Said y Dickey, Biometrika 71, 1984).";
    detailsDfModelTrend: "Δyₜ = α + δt + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ by least squares on {used} rows with k = {k} (Dickey and Fuller, Journal of the American Statistical Association 74, 1979; Said and Dickey, Biometrika 71, 1984).", "Δyₜ = α + δt + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ por mínimos cuadrados sobre {used} filas con k = {k} (Dickey y Fuller, Journal of the American Statistical Association 74, 1979; Said y Dickey, Biometrika 71, 1984).";
    detailsDfModelQuadratic: "Δyₜ = α + δt + ζt² + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ by least squares on {used} rows with k = {k} (Dickey and Fuller, Journal of the American Statistical Association 74, 1979; Said and Dickey, Biometrika 71, 1984).", "Δyₜ = α + δt + ζt² + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ por mínimos cuadrados sobre {used} filas con k = {k} (Dickey y Fuller, Journal of the American Statistical Association 74, 1979; Said y Dickey, Biometrika 71, 1984).";
    detailsDfTau: "H₀: γ = 0, a unit root, against H₁: γ < 0. γ̂ = {gamma} with standard error {se}, so τ = {gamma}/{se} = {tau}.", "H₀: γ = 0, una raíz unitaria, contra H₁: γ < 0. γ̂ = {gamma} con error estándar {se}, así que τ = {gamma}/{se} = {tau}.";
    detailsDfDecision: "τ does not follow Student's t under H₀. MacKinnon's response surfaces give the critical value at {alpha} for {used} rows, {critical} (Queen's Economics Department Working Paper 1227, 2010), and the approximate p-value {p}, for long series (Journal of Business & Economic Statistics 12, 1994). The verdict takes the critical value.", "τ no sigue la t de Student bajo H₀. Las superficies de respuesta de MacKinnon dan el valor crítico al {alpha} para {used} filas, {critical} (Queen's Economics Department Working Paper 1227, 2010), y el valor p aproximado {p}, para series largas (Journal of Business & Economic Statistics 12, 1994). El veredicto toma el valor crítico.";
    detailsDfDecisionP: "τ does not follow Student's t under H₀. MacKinnon's response surfaces give critical values at 1%, 5% and 10% only (Queen's Economics Department Working Paper 1227, 2010), so at {alpha} the verdict takes his approximate p-value {p}, for long series (Journal of Business & Economic Statistics 12, 1994), held between the critical values on either side: τ past the stricter one's rejects and τ short of the looser one's does not.", "τ no sigue la t de Student bajo H₀. Las superficies de respuesta de MacKinnon solo dan valores críticos al 1%, 5% y 10% (Queen's Economics Department Working Paper 1227, 2010), así que al {alpha} el veredicto toma su valor p aproximado {p}, para series largas (Journal of Business & Economic Statistics 12, 1994), sujeto a los valores críticos de los dos lados: si τ pasa el del más estricto se rechaza, y si no llega al del menos estricto no.";
    detailsDfBound: "τ lies past the range his p-value surface was fitted on, so the p-value is only a bound: the one at the end of that range.", "τ queda fuera del rango sobre el que se ajustó su superficie de valores p, así que el valor p es solo una cota: el del extremo de ese rango.";
    detailsDfLagsCriterion: "k has the lowest {criterion} from 0 to {most}, every k compared on the {common} rows the largest leaves; τ is then worked on all the rows k leaves. By default the most tried is the smaller of ⌊12(n/100)^¼⌋ (Schwert, Journal of Business & Economic Statistics 7, 1989) and ⌊n/2⌋ − 3.", "k tiene el menor {criterion} de 0 a {most}, con cada k comparado sobre las {common} filas que deja el mayor; luego τ se calcula sobre todas las filas que deja k. Por defecto el mayor probado es el menor entre ⌊12(n/100)^¼⌋ (Schwert, Journal of Business & Economic Statistics 7, 1989) y ⌊n/2⌋ − 3.";
    detailsDfLagsT: "k is the largest from {most} down whose last lagged change is significant at 5% by Student's t, each k on its own rows (Ng and Perron, Journal of the American Statistical Association 90, 1995). By default the most tried is the smaller of ⌊12(n/100)^¼⌋ (Schwert, Journal of Business & Economic Statistics 7, 1989) and ⌊n/2⌋ − 3.", "k es el mayor, de {most} hacia abajo, cuyo último cambio rezagado es significativo al 5% por la t de Student, cada k sobre sus propias filas (Ng y Perron, Journal of the American Statistical Association 90, 1995). Por defecto el mayor probado es el menor entre ⌊12(n/100)^¼⌋ (Schwert, Journal of Business & Economic Statistics 7, 1989) y ⌊n/2⌋ − 3.";
    detailsDfLagsGiven: "k = {k} was given. Too few lagged changes leave a pattern in eₜ and distort τ; too many weaken the test.", "k = {k} fue dado. Muy pocos cambios rezagados dejan un patrón en eₜ y distorsionan τ; demasiados debilitan la prueba.";
    detailsDfSplit: "Held to the same critical value, τ gives the other verdict for {count} of the {total} values of k tried (see the table).", "Comparado con el mismo valor crítico, τ da el otro veredicto con {count} de los {total} valores de k probados (ver la tabla).";
    detailsDfCaution: "The test has little power against a root just inside the unit circle, and a break in level or slope can pass for a unit root (Perron, Econometrica 57, 1989). It looks for a unit root at lag 1, not a seasonal one.", "La prueba tiene poca potencia contra una raíz apenas dentro del círculo unitario, y un quiebre de nivel o de pendiente puede pasar por una raíz unitaria (Perron, Econometrica 57, 1989). Busca una raíz unitaria en el rezago 1, no una estacional.";
}

/// Below this many values a verdict of drifting says little.
const FEW: f64 = 50.0;

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn count(value: &Value) -> Value {
    num("count", f(value))
}

/// The series after so many differences, as the charts name it.
pub fn series_name(name: &Value, times: usize) -> Value {
    m(["dfSeries0", "dfSeries1", "dfSeries2", "dfSeries3"][times.min(3)], &[("name", name.clone())])
}

/// The critical value at the level chosen, if there is one.
fn critical(value: &Value) -> Option<f64> {
    let alpha = f(&value["alpha"]);
    value["critical"].as_array()?.iter().find(|row| f(&row["alpha"]) == alpha).map(|row| f(&row["value"]))
}

/// The level and critical value that decide when the approximate p-value, worked out for long series,
/// says otherwise: the level's own, else the next stricter that τ passes or the next looser it does not.
fn against_p(value: &Value) -> Option<(f64, f64)> {
    let (alpha, rejected) = (f(&value["alpha"]), value["rejected"] == json!(true));
    if (f(&value["p"]) < alpha) == rejected {
        return None;
    }
    let mut rows = value["critical"].as_array()?.iter().map(|row| (f(&row["alpha"]), f(&row["value"])));
    if rejected { rows.rfind(|row| row.0 <= alpha) } else { rows.find(|row| row.0 >= alpha) }
}

/// How many of the numbers of lagged changes tried give the other verdict, and how many there are.
fn split(value: &Value) -> Option<(usize, usize)> {
    let critical = critical(value)?;
    let rejected = value["rejected"] == json!(true);
    let taus: Vec<f64> = value["table"].as_array()?.iter().filter_map(|row| row["tau"].as_f64()).collect();
    let other = taus.iter().filter(|tau| (**tau <= critical) != rejected).count();
    (other > 0).then_some((other, taus.len()))
}

/// The readings beneath the tables.
pub fn dickey_fuller_readings(value: &Value) -> Vec<Value> {
    let rejected = value["rejected"] == json!(true);
    let alpha = num("percent", f(&value["alpha"]));
    let mut out = vec![match critical(value) {
        Some(critical) => m(
            if rejected { "dfReadYes" } else { "dfReadNo" },
            &[("tau", num("fixed4", f(&value["tau"]))), ("critical", num("fixed4", critical)), ("alpha", alpha)],
        ),
        None if against_p(value).is_some() => {
            let (level, critical) = against_p(value).unwrap_or_default();
            let numbers = [
                ("tau", num("fixed4", f(&value["tau"]))),
                ("critical", num("fixed4", critical)),
                ("level", num("percent", level)),
                ("alpha", alpha),
            ];
            m(if rejected { "dfReadYesLimit" } else { "dfReadNoLimit" }, &numbers)
        }
        None => m(if rejected { "dfReadYesP" } else { "dfReadNoP" }, &[("p", p_shown(f(&value["p"]))), ("alpha", alpha)]),
    }];
    if let Some((other, total)) = split(value) {
        out.push(m("dfReadSplit", &[("count", num("count", other as f64)), ("total", num("count", total as f64))]));
    }
    out
}

/// In plain words and The details.
pub fn dickey_fuller_story(name: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let rejected = value["rejected"] == json!(true);
    let terms = value["terms"].as_str().unwrap_or("constant");
    let difference = f(&value["difference"]);
    let home = p(match terms {
        "none" => "plainDfHomeNone",
        "trend" => "plainDfHomeTrend",
        "quadratic" => "plainDfHomeQuadratic",
        _ => "plainDfHomeConstant",
    });
    let n = count(&value["n"]);
    let mut plain = Vec::new();
    let mut opening = vec![m("plainDfQuestion", &[("name", name.clone()), ("home", home.clone()), ("n", n.clone())])];
    if difference == 1.0 {
        opening.push(p("plainDfChanges"));
    } else if difference > 1.0 {
        opening.push(p("plainDfChangesTwice"));
    }
    plain.push(join(opening));
    let times = chance(f(&value["p"]));
    let mut answer = vec![match (against_p(value), rejected) {
        (Some((level, _)), true) => m("plainDfYesLimit", &[("home", home.clone()), ("rate", num("number", 100.0 * level))]),
        (Some((level, _)), false) => m("plainDfNoLimit", &[("rate", num("number", 100.0 * level))]),
        (None, true) => m("plainDfYes", &[("home", home.clone()), ("chance", times)]),
        (None, false) => m("plainDfNo", &[("chance", times)]),
    }];
    let level = value["estimates"].as_array().and_then(|rows| rows.iter().find(|row| row["kind"] == json!("level")));
    let gamma = level.map_or(f64::NAN, |row| f(&row["estimate"]));
    if !rejected && gamma > 0.0 {
        answer.push(m("plainDfAway", &[("home", home)]));
    }
    if !rejected && f(&value["n"]) < FEW {
        answer.push(m("plainDfFew", &[("n", n)]));
    }
    let split = split(value);
    if let Some((other, total)) = split.filter(|(other, total)| 3 * other >= *total) {
        answer.push(m("plainDfSplit", &[("count", num("count", other as f64)), ("total", num("count", total as f64))]));
    }
    plain.push(join(answer));
    plain.push(p("plainDfSeason"));
    let d = |by: f64| [("d", num("count", difference + by))];
    plain.push(match (rejected, difference) {
        (true, 0.0) if matches!(terms, "trend" | "quadratic") => p("plainDfNextYesLine"),
        (true, 0.0) => p("plainDfNextYes"),
        (true, _) => m("plainDfNextYesDiff", &d(0.0)),
        (false, x) if x < 2.0 => m("plainDfNextNo", &d(1.0)),
        _ => p("plainDfNextNoMore"),
    });

    let (k, used) = (count(&value["lags"]), count(&value["used"]));
    let model = m(
        match terms {
            "none" => "detailsDfModelNone",
            "trend" => "detailsDfModelTrend",
            "quadratic" => "detailsDfModelQuadratic",
            _ => "detailsDfModelConstant",
        },
        &[("used", used.clone()), ("k", k.clone())],
    );
    let tau = m(
        "detailsDfTau",
        &[
            ("gamma", num("sig4", gamma)),
            ("se", num("sig4", level.map_or(f64::NAN, |row| f(&row["se"])))),
            ("tau", num("fixed4", f(&value["tau"]))),
        ],
    );
    let mut details = vec![join(vec![model, tau])];
    let (alpha, shown) = (num("percent", f(&value["alpha"])), p_shown(f(&value["p"])));
    let mut decision = vec![match critical(value) {
        Some(critical) => m("detailsDfDecision", &[("alpha", alpha), ("used", used), ("critical", num("fixed4", critical)), ("p", shown)]),
        None => m("detailsDfDecisionP", &[("alpha", alpha), ("p", shown)]),
    }];
    if value["bound"].is_string() {
        decision.push(p("detailsDfBound"));
    }
    details.push(join(decision));
    let most = count(&value["most"]);
    let mut lags = vec![match value["choice"].as_str() {
        Some("given") => m("detailsDfLagsGiven", &[("k", k)]),
        Some("t") => m("detailsDfLagsT", &[("most", most)]),
        choice => m(
            "detailsDfLagsCriterion",
            &[("criterion", json!(if choice == Some("bic") { "BIC" } else { "AIC" })), ("most", most), ("common", count(&value["common"]))],
        ),
    }];
    if let Some((other, total)) = split {
        lags.push(m("detailsDfSplit", &[("count", num("count", other as f64)), ("total", num("count", total as f64))]));
    }
    details.push(join(lags));
    details.push(p("detailsDfCaution"));
    (plain, details)
}
