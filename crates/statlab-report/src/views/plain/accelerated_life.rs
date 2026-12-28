//! In plain words and The details for Accelerated life testing (P11), with the words of its tables,
//! plots, readings and glossary beyond those the life commands share.

use serde_json::{Value, json};

use super::life_stress::{ALPHA, f, how_many, how_sure, lasting, list_of, sig, spread_detail, text, times_told, units_detail};
use super::{join, list, m, num, p, p_shown};

/// The most conditions of use In plain words tells one by one.
const MOST_USES: usize = 3;

words! {
    // The tables.
    altUnitsCaption: "Units at each condition tested", "Unidades en cada condición probada";
    altCoefCaption: "Relation of life to stress", "Relación de la vida con el esfuerzo";
    altUseCaption: "Times by which units fail, in use", "Tiempos a los que fallan las unidades, en uso";
    altTestedCaption: "Times by which units fail, at the conditions tested", "Tiempos a los que fallan las unidades, en las condiciones probadas";
    altLastingCaption: "Chance of lasting, in use", "Probabilidad de durar, en uso";
    altFactorsCaption: "Acceleration factors", "Factores de aceleración";
    altUseOf: "Use: {name}", "Uso: {name}";
    altTestOf: "Test: {name}", "Prueba: {name}";
    altFactor: "Times longer in use", "Veces más larga en uso";
    altAloneCaption: "Each condition fitted by itself", "Cada condición ajustada por sí sola";
    altAloneOf: "{parameter}, alone", "{parameter}, sola";
    altCommonOf: "{parameter}, model", "{parameter}, modelo";
    altXArrhenius: "1/(kT), {name}", "1/(kT), {name}";
    altXInverse: "1/T, {name}", "1/T, {name}";
    altXPower: "ln {name}", "ln {name}";
    altXLinear: "{name}", "{name}";
    altXProduct: "{a} × {b}", "{a} × {b}";
    altCheckStress: "Stress makes no difference to life", "El esfuerzo no cambia la vida";
    altCheckRelation: "The relation fits every condition", "La relación ajusta todas las condiciones";
    altCheckShape: "One shape for every condition", "Una sola forma para todas las condiciones";
    altCheckScale: "One scale for every condition", "Una sola escala para todas las condiciones";
    // The plots.
    altRelationTitle: "Life against {name}", "Vida frente a {name}";
    altRelationKey: "Each line is the time by which that percent of units fails at each stress, by the model, with its {level}% interval dashed; the axes are stretched so that the relation chosen is a straight line. Points are units that failed, open ones units still running. The lines past the stresses tested are extrapolation.", "Cada recta es el tiempo al que falla ese porcentaje de unidades en cada esfuerzo, según el modelo, con su intervalo de {level} % en línea discontinua; los ejes se estiran para que la relación elegida sea una recta. Los puntos son unidades que fallaron, y los abiertos, unidades que siguen funcionando. Las rectas más allá de los esfuerzos probados son extrapolación.";
    altRelationKeyOther: "Each line is the time by which that percent of units fails at each {name}, by the model, with {other} held at {value} and its {level}% interval dashed; the axes are stretched so that the relation chosen is a straight line. The lines past the stresses tested are extrapolation.", "Cada recta es el tiempo al que falla ese porcentaje de unidades en cada {name}, según el modelo, con {other} fija en {value} y su intervalo de {level} % en línea discontinua; los ejes se estiran para que la relación elegida sea una recta. Las rectas más allá de los esfuerzos probados son extrapolación.";
    altPercentLine: "{percent}% failed", "{percent} % fallado";
    altFailures: "Failed", "Fallaron";
    altRunning: "Still running", "Siguen funcionando";
    altUseGuide: "use", "uso";
    altProbabilityTitle: "Probability plot by condition, {family}", "Gráfica de probabilidad por condición, {family}";
    altProbabilityKey: "Each condition's failures against the distribution: the solid lines share one {spread}, as the model has it, and the dashed ones fit each condition by itself. Points along straight lines support the distribution, and dashed lines as steep as the solid ones support one {spread} for all.", "Las fallas de cada condición frente a la distribución: las rectas continuas comparten una sola {spread}, como la tiene el modelo, y las discontinuas ajustan cada condición por sí sola. Los puntos a lo largo de rectas apoyan la distribución, y las discontinuas tan inclinadas como las continuas apoyan una sola {spread} para todas.";
    altProbabilityKeySome: "{shown} of the {count} conditions, from the lowest stress to the highest: each one's failures against the distribution, with solid lines that share one {spread}, as the model has it, and dashed ones that fit each condition by itself.", "{shown} de las {count} condiciones, del esfuerzo más bajo al más alto: las fallas de cada una frente a la distribución, con rectas continuas que comparten una sola {spread}, como la tiene el modelo, y discontinuas que ajustan cada condición por sí sola.";
    altConditionAlone: "{condition}, alone", "{condition}, sola";
    altTime: "{name}", "{name}";
    // The readings.
    altAt: "{name} = {value}", "{name} = {value}";
    altUseReading: "At {use}, {percent}% of units are expected to have failed by {life} ({level}% interval {lower} to {upper}).", "En {use}, se espera que {percent} % de las unidades hayan fallado al llegar a {life} (intervalo de {level} % de {lower} a {upper}).";
    altEnergyReading: "The activation energy is {energy} eV ({level}% interval {lower} to {upper}).", "La energía de activación es {energy} eV (intervalo de {level} % de {lower} a {upper}).";
    altPowerReading: "Life goes as {name} to the power {power} ({level}% interval {lower} to {upper}).", "La vida va como {name} a la potencia {power} (intervalo de {level} % de {lower} a {upper}).";
    altFactorReading: "Life at {use} is {factor} times as long as at {tested} ({level}% interval {lower} to {upper}).", "La vida en {use} es {factor} veces tan larga como en {tested} (intervalo de {level} % de {lower} a {upper}).";
    altStressShown: "The data give good reason to conclude that the stress changes life (p = {p}).", "Los datos dan buenas razones para concluir que el esfuerzo cambia la vida (p = {p}).";
    altStressNone: "The data do not show that the stress changes life (p = {p}), so nothing said about use rests on them.", "Los datos no muestran que el esfuerzo cambie la vida (p = {p}), así que nada de lo dicho sobre el uso se apoya en ellos.";
    altWrongWay: "Units lasted longer at the higher {name}, the opposite of what an accelerated test counts on.", "Las unidades duraron más con {name} más alta, lo contrario de lo que supone una prueba acelerada.";
    altShapesShown: "The conditions do not share one {spread} (p = {p}): units may be failing for different reasons at different stresses.", "Las condiciones no comparten una sola {spread} (p = {p}): las unidades pueden estar fallando por razones distintas en esfuerzos distintos.";
    altShapesNone: "The conditions give no sign that the {spread} changes from one to another (p = {p}).", "Las condiciones no dan señal de que la {spread} cambie de una a otra (p = {p}).";
    altRelationShown: "The conditions do not fall on the relation chosen (p = {p}), so what it says beyond them is in doubt.", "Las condiciones no caen sobre la relación elegida (p = {p}), así que lo que dice más allá de ellas está en duda.";
    altRelationNone: "The conditions give no sign of straying from the relation chosen (p = {p}).", "Las condiciones no dan señal de apartarse de la relación elegida (p = {p}).";
    altBeyond: "{use} lies outside the conditions tested: what is said there is extrapolation.", "{use} queda fuera de las condiciones probadas: lo que se dice ahí es extrapolación.";
    // Plain words.
    plainAltQuestionUse: "How long will units last in ordinary use ({uses})? Waiting to see would take too long, so {units} units were run under harder conditions ({conditions}), where they wear out sooner, and StatLab works back from there.", "¿Cuánto durarán las unidades en uso normal ({uses})? Esperar a verlo tomaría demasiado, así que {units} unidades se pusieron a trabajar en condiciones más duras ({conditions}), donde se desgastan antes, y StatLab calcula de ahí hacia atrás.";
    plainAltQuestionOnly: "How does the time that units last change with the conditions they work under? {units} units were run under different ones ({conditions}).", "¿Cómo cambia el tiempo que duran las unidades con las condiciones en que trabajan? {units} unidades se pusieron a trabajar en condiciones distintas ({conditions}).";
    plainAltUse: "In use ({use}), StatLab expects {times}.", "En uso ({use}), StatLab espera {times}.";
    plainAltMoreUses: "The tables give the other {count} conditions of use.", "Las tablas dan las otras {count} condiciones de uso.";
    plainAltMoreUsesOne: "The tables give the other condition of use.", "Las tablas dan la otra condición de uso.";
    plainAltFactor: "Units last about {factor} times as long in use as in the hardest test ({tested}), so each hour, day or cycle of that test does the work of about {factor} in use (between {low} and {high}).", "Las unidades duran unas {factor} veces más en uso que en la prueba más dura ({tested}), así que cada hora, día o ciclo de esa prueba hace el trabajo de unos {factor} en uso (entre {low} y {high}).";
    plainAltEnergy: "How strongly heat shortens life has a name, the activation energy: here it is {energy} electronvolts (between {low} and {high}), and the larger it is, the more each extra degree costs.", "Qué tanto acorta la vida el calor tiene un nombre, la energía de activación: aquí es de {energy} electronvoltios (entre {low} y {high}), y cuanto mayor es, más cuesta cada grado adicional.";
    plainAltHalves: "Each time {name} doubles, units last {ratio} times as long as before.", "Cada vez que {name} se duplica, las unidades duran {ratio} veces lo que duraban.";
    plainAltNothing: "the conditions made no difference to how long units last", "las condiciones no cambiaran cuánto duran las unidades";
    plainAltStressYes: "So the data give good reason to conclude that the harder conditions do change how long units last.", "Así que los datos dan buenas razones para concluir que las condiciones más duras sí cambian cuánto duran las unidades.";
    plainAltStressNo: "Until the harder conditions clearly shorten life, the times given for ordinary use have little to stand on, though this is not proof that the conditions do nothing.", "Mientras las condiciones más duras no acorten la vida con claridad, los tiempos dados para el uso normal tienen poco en qué apoyarse, aunque esto no prueba que las condiciones no hagan nada.";
    plainAltWrongWay: "Something is odd: units lasted longer, not shorter, as {name} went up, the opposite of what this kind of test counts on. Check that the columns are the right ones and that the units were typed under the condition they ran at; as it stands, do not use the numbers for ordinary use.", "Algo es extraño: las unidades duraron más, no menos, al subir {name}, lo contrario de lo que supone este tipo de prueba. Revisa que las columnas sean las correctas y que cada unidad esté anotada en la condición en que trabajó; tal como está, no uses los números para el uso normal.";
    plainAltShapeNothing: "units failed in the same pattern at every condition", "las unidades fallaran con el mismo patrón en todas las condiciones";
    plainAltShapesOff: "The units did not fail in the same pattern at every condition.", "Las unidades no fallaron con el mismo patrón en todas las condiciones.";
    plainAltShapesOffWhy: "That often means that something different breaks them at the harder conditions, and then those say little about ordinary use: open the failed units of each condition and see what gave way.", "Eso suele indicar que en las condiciones más duras las rompe algo distinto, y entonces esas condiciones dicen poco del uso normal: abre las unidades que fallaron en cada condición y mira qué cedió.";
    plainAltShapesFine: "The units failed in much the same pattern at every condition, some just sooner than others, which is what lets a hard test speak for ordinary use.", "Las unidades fallaron con un patrón muy parecido en todas las condiciones, solo que unas antes que otras, y eso es lo que permite que una prueba dura hable del uso normal.";
    plainAltRelationNothing: "life really followed the rule chosen ({rule})", "la vida de verdad siguiera la regla elegida ({rule})";
    plainAltRelationOff: "The conditions do not line up on the rule chosen to join them ({rule}).", "Las condiciones no se alinean con la regla elegida para unirlas ({rule}).";
    plainAltRelationOffWhy: "The times for ordinary use lean on that rule, so take them as a rough idea at most, and test nearer to ordinary use before promising anything.", "Los tiempos para el uso normal se apoyan en esa regla, así que tómalos cuando mucho como una idea aproximada, y prueba más cerca del uso normal antes de prometer nada.";
    plainAltRelationFine: "The conditions line up on the rule chosen to join them ({rule}) as closely as luck allows, though that does not prove that it holds further away.", "Las condiciones se alinean con la regla elegida para unirlas ({rule}) tan bien como permite el azar, aunque eso no prueba que valga más lejos.";
    plainAltRelationUnseen: "With so few conditions, nothing here shows whether the rule chosen to join them ({rule}) is right: a third condition in between would.", "Con tan pocas condiciones, nada aquí muestra si la regla elegida para unirlas ({rule}) es la correcta: una tercera condición intermedia lo haría.";
    plainAltRuleArrhenius: "heat speeds up wear as it speeds up a chemical reaction", "el calor acelera el desgaste como acelera una reacción química";
    plainAltRulePower: "each doubling of the stress cuts life by the same share", "cada vez que el esfuerzo se duplica, la vida baja en la misma proporción";
    plainAltRuleLinear: "each step up in the stress cuts life by the same share", "cada paso hacia arriba en el esfuerzo baja la vida en la misma proporción";
    plainAltRuleLinearPlain: "each step up in the stress cuts life by the same amount", "cada paso hacia arriba en el esfuerzo baja la vida en la misma cantidad";
    plainAltRuleTwo: "one for each of the two stresses", "una para cada uno de los dos esfuerzos";
    plainAltBeyondOne: "A warning: no unit was tested at {use}. The nearest condition tested was {tested}, so that answer stretches the rule past anything seen.", "Una advertencia: ninguna unidad se probó en {use}. La condición probada más cercana fue {tested}, así que esa respuesta estira la regla más allá de todo lo visto.";
    plainAltBeyondTime: "The longest any unit was watched is {longest}, and the {life} told above is about {ratio} times that.", "El tiempo más largo que se observó una unidad es {longest}, y los {life} dichos arriba son unas {ratio} veces eso.";
    plainAltBeyondTimeOver: "The longest any unit was watched is {longest}, and the {life} told above lies past that.", "El tiempo más largo que se observó una unidad es {longest}, y los {life} dichos arriba quedan más allá.";
    plainAltBeyondWhy: "If something else wears units out first in ordinary use (rust, dirt, handling), they will fail sooner than this says.", "Si en el uso normal algo distinto las desgasta antes (óxido, suciedad, manejo), fallarán antes de lo que esto dice.";
    plainAltNextGood: "Next, keep a few units running at a condition closer to ordinary use and compare them with these numbers, and open the failed units to check that they broke the way they do in the field.", "Después, deja unas unidades trabajando en una condición más cercana al uso normal y compáralas con estos números, y abre las que fallaron para revisar que se rompieron como se rompen en campo.";
    plainAltNextMore: "Next, test more units, at conditions further apart and for longer, before saying anything about ordinary use.", "Después, prueba más unidades, en condiciones más separadas y por más tiempo, antes de decir algo del uso normal.";
    // The details.
    detailsAltModel: "Life in {times} follows the {family} distribution, whose location depends on the stress: {equation}, fitted by maximum likelihood to {units}. ln L = {ll}, AIC = {aic}.", "La vida en {times} sigue la distribución {family}, cuya ubicación depende del esfuerzo: {equation}, ajustada por máxima verosimilitud a {units}. ln L = {ll}, AIC = {aic}.";
    detailsAltLog: "ln T = {terms} + σε", "ln T = {terms} + σε";
    detailsAltPlain: "T = {terms} + σε", "T = {terms} + σε";
    detailsAltPlus: "{before} + {b}·{x}", "{before} + {b}·{x}";
    detailsAltMinus: "{before} − {b}·{x}", "{before} − {b}·{x}";
    detailsAltStart: "{b}", "{b}";
    detailsAltXArrhenius: "1/(k({name} + 273.15))", "1/(k({name} + 273.15))";
    detailsAltXInverse: "1/({name} + 273.15)", "1/({name} + 273.15)";
    detailsAltXPower: "ln({name})", "ln({name})";
    detailsAltXLinear: "{name}", "{name}";
    detailsAltXProduct: "[{a}]·[{b}]", "[{a}]·[{b}]";
    detailsAltEnergy: "With Arrhenius's relation the slope on 1/(kT) is the activation energy, {energy} eV (SE {se}, {level}% interval {lower} to {upper}), for k = 8.617333×10⁻⁵ eV/K, Boltzmann's constant as the SI defines it, and temperatures in °C plus 273.15. Programs that take 11604.83 for 1/k or 273.16 for 0 °C differ from about the fifth digit on.", "Con la relación de Arrhenius, la pendiente sobre 1/(kT) es la energía de activación, {energy} eV (EE {se}, intervalo de {level} % de {lower} a {upper}), con k = 8.617333×10⁻⁵ eV/K, la constante de Boltzmann como la define el SI, y las temperaturas en °C más 273.15. Los programas que toman 11604.83 como 1/k o 273.16 como 0 °C difieren más o menos a partir del quinto dígito.";
    detailsAltPower: "On ln({name}) the relation is the inverse power law, life ∝ {name}^({b}): the exponent has SE {se} and a {level}% interval from {lower} to {upper}, and life is {ratio} times what it was for each doubling, 2^({b}).", "Sobre ln({name}) la relación es la ley de potencia inversa, vida ∝ {name}^({b}): el exponente tiene EE {se} y un intervalo de {level} % de {lower} a {upper}, y la vida es {ratio} veces la que era por cada duplicación, 2^({b}).";
    detailsAltInteraction: "With the interaction in the model neither slope stands alone: each stress's effect depends on the other's value.", "Con la interacción en el modelo ninguna pendiente vale sola: el efecto de cada esfuerzo depende del valor del otro.";
    detailsAltFactor: "The acceleration factor is e^(μ(use) − μ(test)): {factor} between {use} and {tested} ({level}% interval {lower} to {upper}, on its logarithm). It is the same for every percent failed, since the model lets the stress move the location alone.", "El factor de aceleración es e^(μ(uso) − μ(prueba)): {factor} entre {use} y {tested} (intervalo de {level} % de {lower} a {upper}, sobre su logaritmo). Es el mismo para todo porcentaje que falla, porque el modelo deja que el esfuerzo mueva solo la ubicación.";
    detailsAltStress: "Against a model with no stress, the likelihood ratio is χ² = {chi} on {df} DF, p = {p}.", "Frente a un modelo sin esfuerzo, la razón de verosimilitud es χ² = {chi} con {df} GL, p = {p}.";
    detailsAltShapes: "One {spread} for all against one for each of the {count} conditions with two or more different failure times: χ² = {chi} on {df} DF, p = {p}. A common {spread} is what makes the acceleration a mere change of the time scale.", "Una sola {spread} para todas frente a una para cada una de las {count} condiciones con dos o más tiempos de falla distintos: χ² = {chi} con {df} GL, p = {p}. Una {spread} común es lo que hace de la aceleración un simple cambio de la escala del tiempo.";
    detailsAltShapesNone: "One {spread} for every condition is assumed, not tested: the check takes two or more conditions that can be fitted alone, with about five failures each, since with fewer it finds differences that are not there far more often than its p-value says.", "Se supone, sin probarla, una sola {spread} para todas las condiciones: la revisión necesita dos o más condiciones que se puedan ajustar solas, con unas cinco fallas cada una, pues con menos encuentra diferencias que no existen mucho más seguido de lo que dice su valor p.";
    detailsAltRelation: "The relation against a location of its own for each condition (lack of fit): χ² = {chi} on {df} DF, p = {p}. It can only judge the relation inside the range tested.", "La relación frente a una ubicación propia de cada condición (falta de ajuste): χ² = {chi} con {df} GL, p = {p}. Solo puede juzgar la relación dentro del rango probado.";
    detailsAltRelationNone: "The relation itself is assumed, not tested: there are no more conditions than coefficients, or fewer than five failures a condition.", "La relación misma se supone, sin probarla: no hay más condiciones que coeficientes, o hay menos de cinco fallas por condición.";
    detailsAltPercentiles: "The time by which a share p fails is t = F⁻¹(p) at the location of the condition: y = μ(x) + σΦ⁻¹(p), with Φ the standard distribution.", "El tiempo al que falla una proporción p es t = F⁻¹(p) en la ubicación de la condición: y = μ(x) + σΦ⁻¹(p), con Φ la distribución estándar.";
    detailsAltExtrapolate: "The intervals carry the sampling error alone. Beyond the stresses tested they take the relation as true, and a new failure mode at use, or one that only the test brings on, is outside them.", "Los intervalos llevan solo el error de muestreo. Más allá de los esfuerzos probados toman la relación como cierta, y un modo de falla nuevo en uso, o uno que solo aparece en la prueba, queda fuera de ellos.";
    detailsAltAlone: "{count} of the conditions could not be fitted by themselves (too few different failure times), and still inform the common fit.", "{count} de las condiciones no se pudieron ajustar por sí solas (muy pocos tiempos de falla distintos), y aun así informan el ajuste común.";
    detailsAltReference: "Method: W. Nelson, Accelerated Testing (Wiley, 1990), chapters 2 and 5; W. Q. Meeker and L. A. Escobar, Statistical Methods for Reliability Data (Wiley, 1998), chapters 18 and 19.", "Método: W. Nelson, Accelerated Testing (Wiley, 1990), capítulos 2 y 5; W. Q. Meeker y L. A. Escobar, Statistical Methods for Reliability Data (Wiley, 1998), capítulos 18 y 19.";
    // The glossary.
    altFactorTerm: "Acceleration factor", "Factor de aceleración";
    glossaryAltFactor: "How many times longer units last in use than at a condition tested: with a factor of 16, an hour of test does the wear of 16 hours of use.", "Cuántas veces más duran las unidades en uso que en una condición probada: con un factor de 16, una hora de prueba hace el desgaste de 16 horas de uso.";
    altEnergyTerm: "Activation energy", "Energía de activación";
    glossaryAltEnergy: "In Arrhenius's relation, how strongly heat speeds up the failure, in electronvolts; many electronic failures lie between 0.3 and 1.2 eV.", "En la relación de Arrhenius, qué tanto acelera el calor la falla, en electronvoltios; muchas fallas electrónicas están entre 0.3 y 1.2 eV.";
}

/// A condition in words: "Temperature 55", or "Temperature 55 and Voltage 12".
pub fn condition(meta: &Value, stress: &Value, key: &str) -> Value {
    let names = meta["stresses"].as_array().cloned().unwrap_or_default();
    let at = names.iter().zip(list_of(stress)).map(|(s, v)| m(key, &[("name", s["name"].clone()), ("value", num("sig6", v))])).collect();
    list(at)
}

/// Whether units lasted longer at the higher end of the one stress.
pub fn wrong_way(meta: &Value, value: &Value) -> bool {
    let tested = value["tested"].as_array().cloned().unwrap_or_default();
    meta["stresses"].as_array().is_some_and(|s| s.len() == 1)
        && matches!((tested.first(), tested.last()), (Some(low), Some(high)) if f(&high["location"]) > f(&low["location"]))
}

/// The condition of use's stresses that lie outside those tested.
pub fn beyond(value: &Value, use_at: &Value) -> bool {
    let tested = value["tested"].as_array().cloned().unwrap_or_default();
    list_of(&use_at["stress"]).iter().enumerate().any(|(k, &v)| {
        let seen: Vec<f64> = tested.iter().map(|t| f(&t["stress"][k])).collect();
        !seen.iter().any(|&s| s <= v) || !seen.iter().any(|&s| s >= v)
    })
}

/// The condition tested nearest to one of use: by each stress's distance over its range tested.
fn nearest<'a>(tested: &'a [Value], use_at: &Value) -> Option<&'a Value> {
    let stress = list_of(&use_at["stress"]);
    let width = |k: usize| {
        let seen: Vec<f64> = tested.iter().map(|t| f(&t["stress"][k])).collect();
        let width = seen.iter().copied().fold(f64::MIN, f64::max) - seen.iter().copied().fold(f64::MAX, f64::min);
        if width > 0.0 { width } else { 1.0 }
    };
    let apart = |t: &Value| stress.iter().enumerate().map(|(k, v)| ((f(&t["stress"][k]) - v) / width(k)).powi(2)).sum::<f64>();
    tested.iter().min_by(|a, b| apart(a).total_cmp(&apart(b)))
}

/// The rule that joins the conditions, in plain words.
fn rule(meta: &Value) -> Value {
    let stresses = meta["stresses"].as_array().cloned().unwrap_or_default();
    if stresses.len() > 1 {
        return p("plainAltRuleTwo");
    }
    p(match stresses.first().and_then(|s| s["relation"].as_str()) {
        Some("arrhenius" | "inverse") => "plainAltRuleArrhenius",
        Some("power") => "plainAltRulePower",
        _ if meta["logs"].as_bool() == Some(true) => "plainAltRuleLinear",
        _ => "plainAltRuleLinearPlain",
    })
}

/// The factor between a condition of use and the hardest condition tested.
fn factor_of(value: &Value, design: usize) -> Option<&Value> {
    let factors = value["factors"].as_array()?;
    factors.iter().rfind(|x| x["design"].as_u64() == Some(design as u64) && f(&x["estimate"]).is_finite())
}

/// The model's equation with its numbers.
fn equation(meta: &Value, value: &Value) -> Value {
    let stresses = meta["stresses"].as_array().cloned().unwrap_or_default();
    let mut xs: Vec<Value> = stresses
        .iter()
        .map(|s| {
            let key = match s["relation"].as_str() {
                Some("arrhenius") => "detailsAltXArrhenius",
                Some("inverse") => "detailsAltXInverse",
                Some("power") => "detailsAltXPower",
                _ => "detailsAltXLinear",
            };
            m(key, &[("name", s["name"].clone())])
        })
        .collect();
    if meta["interaction"].as_bool() == Some(true) && xs.len() == 2 {
        xs.push(m("detailsAltXProduct", &[("a", xs[0].clone()), ("b", xs[1].clone())]));
    }
    let coefficients: Vec<f64> = value["coefficients"].as_array().into_iter().flatten().map(|c| f(&c["estimate"])).collect();
    let mut terms = m("detailsAltStart", &[("b", num("sig6", coefficients.first().copied().unwrap_or(f64::NAN)))]);
    for (b, x) in coefficients.iter().skip(1).zip(xs) {
        let key = if *b < 0.0 { "detailsAltMinus" } else { "detailsAltPlus" };
        terms = m(key, &[("before", terms), ("b", num("sig6", b.abs())), ("x", x)]);
    }
    m(if meta["logs"].as_bool() == Some(true) { "detailsAltLog" } else { "detailsAltPlain" }, &[("terms", terms)])
}

/// The two explanations of an accelerated life test.
pub fn accelerated_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let stresses = meta["stresses"].as_array().cloned().unwrap_or_default();
    let tested = value["tested"].as_array().cloned().unwrap_or_default();
    let design = value["design"].as_array().cloned().unwrap_or_default();
    let percents = list_of(&meta["percents"]);
    let times = list_of(&meta["survivalAt"]);
    let level = f(&meta["level"]) / 100.0;
    let logs = meta["logs"].as_bool() == Some(true);
    let interaction = meta["interaction"].as_bool() == Some(true);
    let spread = p(if value["spread"]["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" });
    let at = |stress: &Value| condition(meta, stress, "plainLstAt");

    // The question, the units and how they ended.
    let spans = stresses
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let seen: Vec<f64> = tested.iter().map(|t| f(&t["stress"][k])).collect();
            let (low, high) = (seen.iter().copied().fold(f64::MAX, f64::min), seen.iter().copied().fold(f64::MIN, f64::max));
            if low == high {
                m("plainLstAt", &[("name", s["name"].clone()), ("value", num("sig6", low))])
            } else {
                m("plainLstSpan", &[("name", s["name"].clone()), ("low", num("sig6", low)), ("high", num("sig6", high))])
            }
        })
        .collect();
    let mut values = vec![("units", num("count", f(&value["counts"]["units"]))), ("conditions", list(spans))];
    let mut first = vec![if let Some(one) = design.first() {
        values.push(("uses", at(&one["stress"])));
        m("plainAltQuestionUse", &values)
    } else {
        m("plainAltQuestionOnly", &values)
    }];
    first.extend(how_many(&value["counts"]));
    first.push(m("plainLstUnits", &[("times", text(&meta["times"]))]));
    plain.push(join(first));

    let stress_p = f(&value["stressTest"]["p"]);
    let shown = stress_p < ALPHA;
    let backwards = wrong_way(meta, value) && shown;
    if backwards {
        plain.push(m("plainAltWrongWay", &[("name", stresses[0]["name"].clone())]));
    }

    // Life in use.
    for one in design.iter().take(MOST_USES) {
        let mut said = Vec::new();
        if let Some((clause, sure)) = times_told(&percents, &one["percentiles"], level) {
            said.extend([m("plainAltUse", &[("use", at(&one["stress"])), ("times", clause)]), sure]);
        }
        said.extend(times.iter().take(2).enumerate().filter_map(|(k, &t)| lasting(t, &one["survival"][k])));
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    match design.len().saturating_sub(MOST_USES) {
        0 => {}
        1 => plain.push(p("plainAltMoreUsesOne")),
        more => plain.push(m("plainAltMoreUses", &[("count", num("count", more as f64))])),
    }

    // How much the test hurries life, and how strongly the stress acts.
    let mut hurry = Vec::new();
    if let Some(factor) = factor_of(value, 0).filter(|x| f(&x["estimate"]) > 1.0 && !design.is_empty()) {
        let hardest = &tested[factor["tested"].as_u64().unwrap_or(0) as usize];
        hurry.push(m(
            "plainAltFactor",
            &[
                ("factor", sig(&factor["estimate"])),
                ("tested", at(&hardest["stress"])),
                ("low", sig(&factor["lower"])),
                ("high", sig(&factor["upper"])),
            ],
        ));
    }
    let slope = |k: usize| &value["coefficients"][k + 1];
    if !interaction && !backwards {
        for (k, s) in stresses.iter().enumerate() {
            let b = f(&slope(k)["estimate"]);
            match s["relation"].as_str() {
                Some("arrhenius") if logs && b > 0.0 => hurry.push(m(
                    "plainAltEnergy",
                    &[("energy", num("sig6", b)), ("low", sig(&slope(k)["lower"])), ("high", sig(&slope(k)["upper"]))],
                )),
                Some("power") if logs && b < 0.0 => {
                    hurry.push(m("plainAltHalves", &[("name", s["name"].clone()), ("ratio", num("sig4", 2f64.powf(b)))]));
                }
                _ => {}
            }
        }
    }
    if !hurry.is_empty() {
        plain.push(join(hurry));
    }

    // Whether the stress matters at all, and whether the test may speak for use.
    if stress_p.is_finite() {
        let mut said = how_sure(p("plainAltNothing"), stress_p);
        said.push(p(if shown { "plainAltStressYes" } else { "plainAltStressNo" }));
        plain.push(join(said));
    }
    let shapes_p = f(&value["shapes"]["p"]);
    let relation_p = f(&value["relation"]["p"]);
    if shapes_p < ALPHA {
        let mut said = vec![p("plainAltShapesOff")];
        said.extend(how_sure(p("plainAltShapeNothing"), shapes_p));
        said.push(p("plainAltShapesOffWhy"));
        plain.push(join(said));
    } else if shapes_p.is_finite() {
        plain.push(p("plainAltShapesFine"));
    }
    let rule_is = [("rule", rule(meta))];
    if relation_p < ALPHA {
        let mut said = vec![m("plainAltRelationOff", &rule_is)];
        said.extend(how_sure(m("plainAltRelationNothing", &rule_is), relation_p));
        said.push(p("plainAltRelationOffWhy"));
        plain.push(join(said));
    } else if relation_p.is_finite() {
        plain.push(m("plainAltRelationFine", &rule_is));
    } else {
        plain.push(m("plainAltRelationUnseen", &rule_is));
    }

    // The stretch past what was seen, in this test's own numbers.
    if let Some(one) = design.iter().find(|one| beyond(value, one)) {
        let mut said = Vec::new();
        if let Some(near) = nearest(&tested, one) {
            said.push(m("plainAltBeyondOne", &[("use", at(&one["stress"])), ("tested", at(&near["stress"]))]));
        }
        let longest = tested.iter().map(|t| f(&t["longest"])).fold(f64::MIN, f64::max);
        let told = super::life_stress::told(&percents);
        if let Some(&k) = told.last() {
            let life = f(&one["percentiles"][k]["estimate"]);
            if longest > 0.0 && life > longest {
                let times = (life / longest).round();
                said.push(m(
                    if times < 2.0 { "plainAltBeyondTimeOver" } else { "plainAltBeyondTime" },
                    &[("longest", num("sig6", longest)), ("life", num("sig6", life)), ("ratio", num("count", times))],
                ));
            }
        }
        said.push(p("plainAltBeyondWhy"));
        plain.push(join(said));
    }
    if !backwards {
        plain.push(p(if shown { "plainAltNextGood" } else { "plainAltNextMore" }));
    }

    // The details.
    let two = |v: &Value| num("fixed2", f(v));
    let level_shown = num("number", f(&meta["level"]));
    details.push(join(vec![
        m(
            "detailsAltModel",
            &[
                ("times", text(&meta["times"])),
                ("family", crate::scripts::life_stress::family_name(meta)),
                ("equation", equation(meta, value)),
                ("units", units_detail(&value["counts"])),
                ("ll", sig(&value["logLikelihood"])),
                ("aic", two(&value["aic"])),
            ],
        ),
        spread_detail(meta, value),
    ]));
    let mut effect = Vec::new();
    if interaction {
        effect.push(p("detailsAltInteraction"));
    } else {
        for (k, s) in stresses.iter().enumerate() {
            let c = slope(k);
            let common = [
                ("se", num("sig4", f(&c["se"]))),
                ("level", level_shown.clone()),
                ("lower", sig(&c["lower"])),
                ("upper", sig(&c["upper"])),
            ];
            match s["relation"].as_str() {
                Some("arrhenius") if logs => {
                    let mut values = vec![("energy", sig(&c["estimate"]))];
                    values.extend(common);
                    effect.push(m("detailsAltEnergy", &values));
                }
                Some("power") if logs => {
                    let mut values =
                        vec![("name", s["name"].clone()), ("b", sig(&c["estimate"])), ("ratio", num("sig4", 2f64.powf(f(&c["estimate"]))))];
                    values.extend(common);
                    effect.push(m("detailsAltPower", &values));
                }
                _ => {}
            }
        }
    }
    if let (Some(factor), Some(one)) = (factor_of(value, 0), design.first()) {
        effect.push(m(
            "detailsAltFactor",
            &[
                ("factor", sig(&factor["estimate"])),
                ("use", condition(meta, &one["stress"], "altAt")),
                ("tested", condition(meta, &tested[factor["tested"].as_u64().unwrap_or(0) as usize]["stress"], "altAt")),
                ("level", level_shown.clone()),
                ("lower", sig(&factor["lower"])),
                ("upper", sig(&factor["upper"])),
            ],
        ));
    }
    if !effect.is_empty() {
        details.push(join(effect));
    }
    let tests = |test: &Value| vec![("chi", two(&test["chi"])), ("df", num("count", f(&test["df"]))), ("p", p_shown(f(&test["p"])))];
    let mut checks = Vec::new();
    if stress_p.is_finite() {
        checks.push(m("detailsAltStress", &tests(&value["stressTest"])));
    }
    if shapes_p.is_finite() {
        let mut values = tests(&value["shapes"]);
        let count = value["shapes"]["conditions"].as_array().map_or(0, Vec::len);
        values.extend([("spread", spread.clone()), ("count", num("count", count as f64))]);
        checks.push(m("detailsAltShapes", &values));
    } else if value["spread"].is_object() && value["spread"]["fixed"].as_bool() != Some(true) {
        checks.push(m("detailsAltShapesNone", &[("spread", spread)]));
    }
    checks.push(if relation_p.is_finite() { m("detailsAltRelation", &tests(&value["relation"])) } else { p("detailsAltRelationNone") });
    let refused = tested.iter().filter(|t| t["ownLocation"].is_null()).count();
    if refused > 0 {
        checks.push(m("detailsAltAlone", &[("count", num("count", refused as f64))]));
    }
    details.push(join(checks));
    details.push(join(vec![p("detailsAltPercentiles"), p(if logs { "detailsLstIntervals" } else { "detailsLstIntervalsPlain" })]));
    details.push(p("detailsAltExtrapolate"));
    details.push(join(vec![p("detailsLstNumerics"), p("detailsAltReference")]));
    (plain, details)
}

/// The names of the checks' rows.
pub fn check_names(value: &Value) -> [Value; 3] {
    let shape = value["spread"]["name"] == json!("shape");
    [p("altCheckStress"), p("altCheckRelation"), p(if shape { "altCheckShape" } else { "altCheckScale" })]
}
