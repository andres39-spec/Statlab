//! In plain words and The details for capability, the Pareto chart, the cause-and-effect diagram
//! and the chunky-data check.

use serde_json::Value;

use super::{join, list, m, p};
use crate::i18n::Lang;
use crate::views::pareto::is_integer;
use crate::views::results::{CauseEffectResult, ChunkyResult, ParetoResult};
use crate::views::test_result::render;
use crate::views::tick;
use statlab_data::js;
use statlab_data::regional::Regional;

words! {
    plainCapWhatBoth: "This check asks whether the process fits inside its specification, the range of values the customer accepts: here from {lsl} to {usl}.", "Esta revisión pregunta si el proceso cabe dentro de su especificación, el rango de valores que el cliente acepta: aquí de {lsl} a {usl}.";
    plainCapWhatLower: "This check asks whether the process fits inside its specification, the values the customer accepts: here at least {lsl}.", "Esta revisión pregunta si el proceso cabe dentro de su especificación, los valores que el cliente acepta: aquí al menos {lsl}.";
    plainCapWhatUpper: "This check asks whether the process fits inside its specification, the values the customer accepts: here at most {usl}.", "Esta revisión pregunta si el proceso cabe dentro de su especificación, los valores que el cliente acepta: aquí cuando mucho {usl}.";
    plainCapSpread: "The {n} values of {name} average {mean}, and they sit a typical distance of {sd} from that average (their standard deviation).", "Los {n} valores de {name} promedian {mean}, y quedan a una distancia típica de {sd} de ese promedio (su desviación estándar).";
    plainCapScore: "The main score, Ppk, is {ppk}. It counts how many times three of those typical distances fit between the average and the nearer end of the specification: at 1 the ordinary spread just reaches that end, and 1.33 or more is the usual minimum, which leaves room to spare.", "La calificación principal, Ppk, es {ppk}. Cuenta cuántas veces caben tres de esas distancias típicas entre el promedio y el extremo más cercano de la especificación: en 1 la variación ordinaria apenas llega a ese extremo, y 1.33 o más es el mínimo usual, que deja margen.";
    plainCapGood: "So the process fits inside the spec with room to spare.", "Así que el proceso cabe dentro de la especificación con margen.";
    plainCapShort: "So it fits inside the spec, but with less room than the usual minimum: a small drift would push parts out.", "Así que cabe dentro de la especificación, pero con menos margen que el mínimo usual: un pequeño desvío sacaría piezas.";
    plainCapPoor: "Below 1, the ordinary spread already reaches past the specification, so some parts come out of spec even when nothing goes wrong.", "Debajo de 1, la variación ordinaria ya pasa de la especificación, así que algunas piezas salen fuera aunque nada falle.";
    plainCapOffCenter: "The average sits {offset} from the middle of the specification, toward its {side}; centered, the score would be {pp}.", "El promedio queda a {offset} del centro de la especificación, hacia su {side}; centrado, la calificación sería {pp}.";
    plainCapUpperEnd: "upper end", "extremo superior";
    plainCapLowerEnd: "lower end", "extremo inferior";
    plainCapShifts: "The score over the whole run ({ppk}) is lower than the short-term one, Cpk ({cpk}), which looks only within samples: the process drifts or shifts between samples, and steadying it would raise the score.", "La calificación de toda la corrida ({ppk}) es menor que la de corto plazo, Cpk ({cpk}), que mira solo dentro de las muestras: el proceso se desvía o se mueve entre muestras, y estabilizarlo subiría la calificación.";
    plainCapPpm: "A bell-shaped curve fitted to these values, with most values near the middle, predicts about {ppm} parts per million outside the specification.", "Una curva de campana ajustada a estos valores, con la mayoría de los valores cerca del centro, predice unas {ppm} piezas por millón fuera de la especificación.";
    plainCapFew: "These scores rest on only {n} values, too few to pin them down: a second sample of the same size could easily give scores a good deal higher or lower, so collect at least 30, better 100, before deciding.", "Estas calificaciones se apoyan en solo {n} valores, muy pocos para fijarlas: otra muestra del mismo tamaño podría dar fácilmente calificaciones bastante más altas o más bajas, así que junta al menos 30, mejor 100, antes de decidir.";
    plainCapPpmTiny: "A bell-shaped curve fitted to these values, with most values near the middle, predicts fewer than {ppm} parts per million outside the specification: practically none.", "Una curva de campana ajustada a estos valores, con la mayoría de los valores cerca del centro, predice menos de {ppm} piezas por millón fuera de la especificación: prácticamente ninguna.";
    plainCapObservedNone: "None of the {n} values in the data falls outside it.", "Ninguno de los {n} valores de los datos queda fuera de ella.";
    plainCapObservedOne: "One of the {n} values in the data falls outside it.", "Uno de los {n} valores de los datos queda fuera de ella.";
    plainCapObserved: "{count} of the {n} values in the data fall outside it.", "{count} de los {n} valores de los datos quedan fuera de ella.";
    plainCapInterval: "From a sample this size the score is not exact: the true Ppk is likely between {low} and {high}, a range worked out so that it catches the true value {share} times.", "Con una muestra de este tamaño la calificación no es exacta: la Ppk verdadera probablemente está entre {low} y {high}, un rango calculado para que atrape el valor verdadero {share} veces.";
    plainCapBound: "From a sample this size the score is not exact: the true Ppk is likely at least {low}, a bound worked out so that it catches the true value {share} times.", "Con una muestra de este tamaño la calificación no es exacta: la Ppk verdadera probablemente es al menos {low}, un límite calculado para que atrape el valor verdadero {share} veces.";
    plainCapGiven: "The average or the spread comes from values you gave, not from these data.", "El promedio o la variación vienen de valores que diste, no de estos datos.";
    plainCapBell: "The values look close enough to bell-shaped, with most values near the middle, for these scores to hold.", "Los valores se ven lo bastante parecidos a una campana, con la mayoría de los valores cerca del centro, para que estas calificaciones valgan.";
    plainCapNotBell: "The values do not look bell-shaped, with most values near the middle: data this far from a bell would turn up {chance} if the process really made one. So the scores and the parts per million may mislead.", "Los valores no se ven en forma de campana, con la mayoría de los valores cerca del centro: datos tan lejos de una campana saldrían {chance} si el proceso de verdad diera una. Así que las calificaciones y las piezas por millón podrían engañar.";
    plainCapNotBellBelow: "The values do not look bell-shaped, with most values near the middle: data this far from a bell would turn up less often than {chance} if the process really made one. So the scores and the parts per million may mislead.", "Los valores no se ven en forma de campana, con la mayoría de los valores cerca del centro: datos tan lejos de una campana saldrían menos de {chance} si el proceso de verdad diera una. Así que las calificaciones y las piezas por millón podrían engañar.";
    plainCapAssume: "These scores assume the values are bell-shaped, with most values near the middle and fewer toward the ends; the summary version of this check tests that, and whether the process stayed steady.", "Estas calificaciones suponen que los valores tienen forma de campana, con la mayoría de los valores cerca del centro y menos hacia los extremos; la versión de resumen de esta revisión lo comprueba, y también si el proceso se mantuvo estable.";
    plainCapSteady: "Its control charts, which plot the values in time order, show no point breaking a rule for special causes, the patterns ordinary variation rarely makes, so the process looks steady and these scores describe it.", "Sus gráficas de control, que grafican los valores en el orden en que se tomaron, no muestran ningún punto que rompa una regla de causas especiales, los patrones que la variación ordinaria casi nunca da, así que el proceso se ve estable y estas calificaciones lo describen.";
    plainCapUnsteadyOne: "On its control charts, which plot the values in time order, one point breaks a rule for special causes, the patterns ordinary variation rarely makes: the process was not fully steady, so these scores may not hold later.", "En sus gráficas de control, que grafican los valores en el orden en que se tomaron, un punto rompe una regla de causas especiales, los patrones que la variación ordinaria casi nunca da: el proceso no estuvo del todo estable, así que estas calificaciones quizá no valgan después.";
    plainCapUnsteady: "On its control charts, which plot the values in time order, {count} points break a rule for special causes, the patterns ordinary variation rarely makes: the process was not steady, so these scores may not hold later.", "En sus gráficas de control, que grafican los valores en el orden en que se tomaron, {count} puntos rompen una regla de causas especiales, los patrones que la variación ordinaria casi nunca da: el proceso no estuvo estable, así que estas calificaciones quizá no valgan después.";
    plainCapNextGood: "Next: keep it there with a control chart, which plots new values in time order, and check again after any change to the process.", "Siguiente paso: mantenlo así con una gráfica de control, que grafica los valores nuevos en el orden en que se toman, y vuelve a revisar después de cualquier cambio al proceso.";
    plainCapNextCenter: "Next: move the average toward the middle of the specification first, which is usually easier than cutting the spread; then work on the spread if the score is still short.", "Siguiente paso: mueve primero el promedio hacia el centro de la especificación, que suele ser más fácil que reducir la variación; después trabaja en la variación si la calificación sigue corta.";
    plainCapNextSpread: "Next: cut the spread by finding its biggest sources; a narrower spread raises every score.", "Siguiente paso: reduce la variación buscando sus fuentes más grandes; una variación más angosta sube todas las calificaciones.";
    plainCapNoData: "{name} has too few values to say whether the process fits inside the spec.", "{name} tiene muy pocos valores para decir si el proceso cabe dentro de la especificación.";
    plainCapNoSpread: "All the values of {name} are the same, so there is no spread to compare with the specification.", "Todos los valores de {name} son iguales, así que no hay variación que comparar con la especificación.";
    detailsCap: "Cp = (USL − LSL)/(kσ_within) and Cpk = min(USL − μ, μ − LSL)/(kσ_within/2), with k = {k}; Pp and Ppk use the overall standard deviation instead, and the predicted PPM comes from the normal curve (Montgomery, Introduction to Statistical Quality Control, ch. 8).", "Cp = (LSE − LIE)/(kσ_dentro) y Cpk = mín(LSE − μ, μ − LIE)/(kσ_dentro/2), con k = {k}; Pp y Ppk usan en cambio la desviación estándar general, y las PPM previstas salen de la curva normal (Montgomery, Introduction to Statistical Quality Control, cap. 8).";
    detailsCapHere: "Here Ppk = {ppk}, from a mean of {mean} and an overall standard deviation of {sd}.", "Aquí Ppk = {ppk}, con una media de {mean} y una desviación estándar general de {sd}.";

    plainPaWhat: "A Pareto chart sorts the kinds of problem from the biggest share of the total to the smallest, so the few that cause most of the trouble stand out.", "Un diagrama de Pareto ordena los tipos de problema de la mayor parte del total a la menor, para que resalten los pocos que causan la mayor parte del problema.";
    plainPaTotal: "{total} in all across {categories} kinds; the biggest, {top}, makes up {percent} of them.", "{total} en total entre {categories} tipos; el mayor, {top}, es el {percent} de ellos.";
    plainPaTotalBy: "{group}: {total} in all across {categories} kinds; the biggest, {top}, makes up {percent} of them.", "{group}: {total} en total entre {categories} tipos; el mayor, {top}, es el {percent} de ellos.";
    plainPaVital: "Just {m} of the {k} kinds ({names}) make up {percent} of the total: fix those first and most of the trouble goes away.", "Solo {m} de los {k} tipos ({names}) suman el {percent} del total: arregla esos primero y se va la mayor parte del problema.";
    plainPaFlat: "The trouble is spread out: it takes {m} of the {k} kinds to reach 80 of every 100 problems, so no small group stands out.", "El problema está repartido: se necesitan {m} de los {k} tipos para llegar a 80 de cada 100 problemas, así que ningún grupo pequeño resalta.";
    plainPaOther: "The rarest kinds are lumped together in one bar, Other, so the chart stays readable.", "Los tipos más raros se juntan en una barra, Otros, para que la gráfica se lea fácil.";
    plainPaOtherName: "Other", "Otros";
    plainPaZero: "Every count is 0, so there is nothing to rank.", "Todos los conteos son 0, así que no hay nada que ordenar.";
    plainPaEmpty: "There is nothing to chart.", "No hay nada que graficar.";
    plainPaEmptyBy: "{group}: there is nothing to chart.", "{group}: no hay nada que graficar.";
    plainPaNext: "Next: dig into the biggest bar first, for example with a cause-and-effect diagram of what could cause it, and count again after a fix to see whether it shrank.", "Siguiente paso: investiga primero la barra más grande, por ejemplo con un diagrama de causa y efecto de lo que podría causarla, y vuelve a contar después de un arreglo para ver si bajó.";
    detailsPa: "Bars in decreasing order of count, with the cumulative percentage as a line; the vital few are the bars that reach 80% of the total, named when they are at most 40% of the categories (Juran's Pareto principle).", "Barras en orden decreciente de conteo, con el porcentaje acumulado como línea; los pocos vitales son las barras que llegan al 80% del total, nombradas cuando son a lo más el 40% de las categorías (el principio de Pareto de Juran).";

    plainCeWhat: "A cause-and-effect diagram, or fishbone, lists the possible causes of a problem, grouped on branches such as people, methods and machines. It holds ideas, not measurements: nothing in it is proven yet.", "Un diagrama de causa y efecto, o espina de pescado, enlista las posibles causas de un problema, agrupadas en ramas como personas, métodos y máquinas. Guarda ideas, no mediciones: nada en él está probado todavía.";
    plainCeCount: "It lists {n} possible causes of {effect} on {k} branches; the fullest branch, {top}, has {count}.", "Enlista {n} posibles causas de {effect} en {k} ramas; la rama más llena, {top}, tiene {count}.";
    plainCeCountOne: "It lists one possible cause of {effect}, on the branch {top}.", "Enlista una posible causa de {effect}, en la rama {top}.";
    plainCeTheEffect: "the problem", "el problema";
    plainCeEmpty: "Some branches have no causes yet ({labels}): it is worth asking whether something there could matter.", "Algunas ramas no tienen causas todavía ({labels}): vale la pena preguntar si algo ahí podría importar.";
    plainCeNone: "No causes are listed yet.", "Todavía no hay causas enlistadas.";
    plainCeNext: "Next: pick the causes the team thinks most likely and check them with data, for example by counting how often each happens on a Pareto chart, or by comparing settings with a test.", "Siguiente paso: escoge las causas que el equipo cree más probables y revísalas con datos, por ejemplo contando qué tan seguido pasa cada una en un diagrama de Pareto, o comparando ajustes con una prueba.";
    detailsCe: "An Ishikawa diagram: the effect at the head, the categories as main bones (often people, machines, methods, materials, measurement and environment) and the causes as smaller bones. It organizes hypotheses for later testing; it carries no data.", "Un diagrama de Ishikawa: el efecto en la cabeza, las categorías como espinas principales (a menudo personas, máquinas, métodos, materiales, medición y entorno) y las causas como espinas menores. Organiza hipótesis para probarlas después; no lleva datos.";

    plainCkWhat: "This check asks whether the measurements were recorded finely enough to show how the process varies. When values are recorded in steps that are too coarse, most of the small ups and downs vanish, and charts built on them raise false alarms.", "Esta revisión pregunta si las mediciones se registraron con suficiente detalle para mostrar cómo varía el proceso. Cuando los valores se registran en pasos demasiado gruesos, desaparece la mayoría de las pequeñas subidas y bajadas, y las gráficas hechas con ellos dan falsas alarmas.";
    plainCkRow: "{name}: {n} values recorded in steps of {increment}, with {distinct} different values among them.", "{name}: {n} valores registrados en pasos de {increment}, con {distinct} valores distintos entre ellos.";
    plainCkConstant: "{name}: all {n} values are the same, so there is no variation to see.", "{name}: los {n} valores son iguales, así que no hay variación que ver.";
    plainCkNoRanges: "{name} has too few values to judge.", "{name} tiene muy pocos valores para juzgar.";
    plainCkAdequate: "Recorded in these steps, the spread within a sample can take {count} different sizes before it counts as unusual, enough to show how the process varies: the records are fine enough.", "Registrada en estos pasos, la variación dentro de una muestra puede tomar {count} tamaños distintos antes de contar como rara, suficientes para mostrar cómo varía el proceso: los registros son lo bastante finos.";
    plainCkBorderline: "Recorded in these steps, the spread within a sample can take only {count} different sizes before it counts as unusual, just enough: charts will work, but recording one more digit would help.", "Registrada en estos pasos, la variación dentro de una muestra solo puede tomar {count} tamaños distintos antes de contar como rara, apenas suficientes: las gráficas funcionarán, pero registrar un dígito más ayudaría.";
    plainCkChunky: "Recorded in these steps, the spread within a sample can take only {count} different sizes before it counts as unusual, too few: the records are chunky, and a control chart of them, which plots them in time order, would flag points that are not really unusual.", "Registrada en estos pasos, la variación dentro de una muestra solo puede tomar {count} tamaños distintos antes de contar como rara, muy pocos: los registros son gruesos, y una gráfica de control de ellos, que los grafica en el orden en que se tomaron, marcaría puntos que en realidad no son raros.";
    plainCkSevere: "Recorded in these steps, the spread within a sample can take only {count} different sizes before it counts as unusual, far too few: the records hide almost all the variation, and any chart of them would mislead.", "Registrada en estos pasos, la variación dentro de una muestra solo puede tomar {count} tamaños distintos antes de contar como rara, demasiado pocos: los registros esconden casi toda la variación, y cualquier gráfica de ellos engañaría.";
    plainCkNextFine: "Next: these records can go on to control charts, which plot them in time order, and to checking whether the process fits inside its spec.", "Siguiente paso: estos registros pueden pasar a gráficas de control, que los grafican en el orden en que se tomaron, y a revisar si el proceso cabe dentro de su especificación.";
    plainCkNextChunky: "Next: record more digits, with a finer gauge or less rounding, before trusting control charts of these data, which plot them in time order; the rule of thumb is at least five different sizes.", "Siguiente paso: registra más dígitos, con un instrumento más fino o redondeando menos, antes de confiar en gráficas de control de estos datos, que los grafican en el orden en que se tomaron; la regla práctica es al menos cinco tamaños distintos.";
    detailsCk: "Wheeler's rule for chunky data: count the possible values of the range, multiples of the measurement increment, below the upper range limit (D4·R̄ for subgroups, 3.267·MR̄ for moving ranges); fewer than four of them for moving ranges, or five for subgroups, means the increment is too coarse (Wheeler, \"What is Chunky Data?\", Quality Digest).", "La regla de Wheeler para datos gruesos: cuenta los valores posibles del rango, múltiplos del incremento de medición, debajo del límite superior del rango (D4·R̄ para subgrupos, 3.267·RM̄ para rangos móviles); menos de cuatro para rangos móviles, o cinco para subgrupos, quiere decir que el incremento es demasiado grueso (Wheeler, \"What is Chunky Data?\", Quality Digest).";
}

fn s(text: String) -> Value {
    Value::String(text)
}

fn number(value: f64) -> Value {
    s(js::number_to_string(value))
}

/// The Pareto chart: the total, the most common kind, the vital few, what to do next.
pub fn pareto_story(result: &ParetoResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    const VITAL: f64 = 80.0;
    let write_count = |value: f64| s(tick(value, if is_integer(value) { 0.0 } else { js::max(result.decimals, 1.0) }, regional));
    let write_percent = |value: Option<f64>| s(value.map_or_else(|| "*".to_owned(), |value| format!("{}%", tick(value, 1.0, regional))));
    let label_of = |label: &Option<String>| label.clone().map_or_else(|| p("plainPaOtherName"), s);
    let mut plain = vec![p("plainPaWhat")];
    let mut other = false;
    for group in &result.groups {
        let group_name = || s(group.name.clone().unwrap_or_default());
        let categories: f64 = group.bars.iter().map(|bar| if bar.label.is_none() { bar.combined } else { 1.0 }).sum();
        let Some(top) = group.bars.first() else {
            plain.push(if group.name.is_some() { m("plainPaEmptyBy", &[("group", group_name())]) } else { p("plainPaEmpty") });
            continue;
        };
        if group.total <= 0.0 {
            plain.push(p("plainPaZero"));
            continue;
        }
        let mut said = Vec::new();
        let values = [
            ("group", group_name()),
            ("total", write_count(group.total)),
            ("categories", number(categories)),
            ("top", label_of(&top.label)),
            ("percent", write_percent(top.percent)),
        ];
        said.push(m(if group.name.is_some() { "plainPaTotalBy" } else { "plainPaTotal" }, &values));
        let reach = group.bars.iter().position(|bar| bar.cumulative.unwrap_or(0.0) >= VITAL - 1e-9);
        if let Some(reach) = reach
            && group.bars[reach].label.is_some()
            && categories > 2.0
        {
            let count = reach + 1;
            if count as f64 <= js::max(1.0, (categories * 0.4).ceil()) {
                let names = group.bars[..count].iter().map(|bar| label_of(&bar.label)).collect();
                said.push(m(
                    "plainPaVital",
                    &[
                        ("m", s(count.to_string())),
                        ("k", number(categories)),
                        ("names", list(names)),
                        ("percent", write_percent(group.bars[reach].cumulative)),
                    ],
                ));
            } else {
                said.push(m("plainPaFlat", &[("m", s(count.to_string())), ("k", number(categories))]));
            }
        }
        other |= group.bars.iter().any(|bar| bar.label.is_none()) && result.combine.is_some();
        plain.push(join(said));
    }
    let mut closing = Vec::new();
    if other {
        closing.push(p("plainPaOther"));
    }
    closing.push(p("plainPaNext"));
    plain.push(join(closing));
    (render(&plain, 0.0, regional, lang), render(&[p("detailsPa")], 0.0, regional, lang))
}

/// The cause-and-effect diagram: how many causes, the fullest branch, the empty ones.
pub fn cause_effect_story(result: &CauseEffectResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainCeWhat")];
    let total: usize = result.branches.iter().map(|branch| branch.causes.len()).sum();
    let mut said = Vec::new();
    if total == 0 {
        said.push(p("plainCeNone"));
    } else {
        let mut top = &result.branches[0];
        for branch in &result.branches[1..] {
            if branch.causes.len() > top.causes.len() {
                top = branch;
            }
        }
        let effect = if result.effect.is_empty() { p("plainCeTheEffect") } else { s(result.effect.clone()) };
        said.push(if total == 1 {
            m("plainCeCountOne", &[("effect", effect), ("top", s(top.label.clone()))])
        } else {
            m(
                "plainCeCount",
                &[
                    ("n", s(total.to_string())),
                    ("effect", effect),
                    ("k", s(result.branches.len().to_string())),
                    ("top", s(top.label.clone())),
                    ("count", s(top.causes.len().to_string())),
                ],
            )
        });
        let empty: Vec<Value> =
            result.branches.iter().filter(|branch| branch.causes.is_empty()).map(|branch| s(branch.label.clone())).collect();
        if !empty.is_empty() {
            said.push(m("plainCeEmpty", &[("labels", list(empty))]));
        }
    }
    plain.push(join(said));
    plain.push(p("plainCeNext"));
    (render(&plain, 0.0, regional, lang), render(&[p("detailsCe")], 0.0, regional, lang))
}

/// The chunky-data check: each column's recording step and whether it is fine enough.
pub fn chunky_story(result: &ChunkyResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainCkWhat")];
    let mut chunky = false;
    let mut judged = false;
    for row in &result.rows {
        let name = || s(row.name.clone());
        if row.n == 0.0 {
            plain.push(m("plainCkNoRanges", &[("name", name())]));
            continue;
        }
        let mut said = Vec::new();
        match row.increment {
            None if !row.given => said.push(m("plainCkConstant", &[("name", name()), ("n", number(row.n))])),
            _ => {
                let increment = row.increment.map_or_else(|| "*".to_owned(), |value| crate::views::chunky::plain(value, regional));
                said.push(m(
                    "plainCkRow",
                    &[("name", name()), ("n", number(row.n)), ("increment", s(increment)), ("distinct", number(row.distinct))],
                ));
            }
        }
        if row.limits.is_empty() && row.increment.is_some() {
            said.push(m("plainCkNoRanges", &[("name", name())]));
        }
        for limits in &row.limits {
            judged = true;
            let key = match limits.verdict.as_str() {
                "adequate" => "plainCkAdequate",
                "borderline" => "plainCkBorderline",
                "chunky" => "plainCkChunky",
                _ => "plainCkSevere",
            };
            chunky |= key == "plainCkChunky" || key == "plainCkSevere";
            said.push(m(key, &[("count", number(limits.values))]));
        }
        plain.push(join(said));
    }
    if judged {
        plain.push(p(if chunky { "plainCkNextChunky" } else { "plainCkNextFine" }));
    }
    (render(&plain, 0.0, regional, lang), render(&[p("detailsCk")], 0.0, regional, lang))
}
