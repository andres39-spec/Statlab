---
title: Análisis de concordancia de atributos: kappa e inspectores
description: Cómo el análisis de concordancia de atributos evalúa a inspectores consigo mismos, entre sí y contra un estándar, con intervalos exactos y kappa de Fleiss.
slug: analisis-de-concordancia-de-atributos
category: msa
tools: stat.quality.attribute-agreement
related: attribute-gage-study, gage-study-worksheet, measurement-system-analysis-explained, cross-tabulation-chi-square, gage-rr-crossed
updated: 2026-12-21
---

El **análisis de concordancia de atributos** evalúa un sistema de medición cuyo resultado es una categoría y no un número: pasa o no pasa, un tipo de defecto, una calificación de 1 a 5. Es la contraparte de un [estudio R&R cruzado](learn:gage-rr-crossed) para los juicios. Varios evaluadores califican el mismo conjunto de artículos más de una vez, sin saber cuál es cuál, y el análisis hace tres preguntas: ¿cada evaluador coincide consigo mismo?, ¿los evaluadores coinciden entre sí?, ¿coinciden con la respuesta correcta?

## En palabras sencillas

Algunas inspecciones terminan en un juicio, no en un número: pasa o no pasa, rayón o golpe. Para confiar en esos juicios deben cumplirse tres cosas: cada inspector da la misma respuesta cuando le enseñan otra vez la misma pieza, los inspectores coinciden entre sí y coinciden con la respuesta correcta. Un estudio de concordancia por atributos revisa las tres. Varios inspectores juzgan dos veces el mismo grupo de piezas, sin saber cuál es cuál, y el estudio cuenta qué tan seguido coinciden sus respuestas.

## Cuándo usarlo

- Inspección visual: rayones, color, soldaduras, calidad de impresión, defectos cosméticos.
- Cualquier decisión de pasa/no pasa o de categoría tomada por una persona, o por un probador que no puedes medir en una escala continua.
- Antes de usar datos de inspección para un [diagrama de Pareto](learn:pareto-chart) o una gráfica P, para confirmar que los conteos significan lo que dicen.
- Cuando tienes un estándar conocido para cada artículo (de un panel de expertos o de una medición precisa) y quieres saber con qué frecuencia aciertan los inspectores. Sin estándar, el estudio todavía mide la consistencia.

## Cómo funciona

Cada evaluador califica cada artículo al menos dos veces, en un orden aleatorio distinto cada vez. Los resultados se resumen como porcentajes de artículos, cada uno con un intervalo de confianza exacto (Clopper-Pearson) de 95%:

- **Dentro del evaluador:** artículos en los que el evaluador dio la misma calificación en todos los ensayos.
- **Cada evaluador contra el estándar:** artículos en los que todas las calificaciones de ese evaluador coinciden con el estándar.
- **Entre evaluadores:** artículos en los que todas las calificaciones de todos los evaluadores son iguales.
- **Todos los evaluadores contra el estándar:** artículos en los que todas las calificaciones coinciden con el estándar.

La concordancia puede darse por azar: dos inspectores que aprueban 90% de los artículos al azar coincidirán seguido. La **kappa de Fleiss** corrige eso. Para N artículos, cada uno calificado n veces, con n_ij calificaciones del artículo i en la categoría j:

```formula
P_i = Σ_j n_ij (n_ij − 1) / (n (n − 1))
P̄ = promedio de P_i
p_j = Σ_i n_ij / (N n)
P̄_e = Σ_j p_j²
κ = (P̄ − P̄_e) / (1 − P̄_e)
```

κ = 1 es concordancia perfecta; κ = 0 es lo que daría el azar. Dentro del evaluador, las n calificaciones son los ensayos de ese evaluador; entre evaluadores, son todas las calificaciones del artículo. Contra el estándar, cada calificación se empareja con el valor del estándar.

Las reglas prácticas varían. Un conjunto común llama buena a una kappa mayor que 0.75 y pobre a una menor que 0.40; muchos equipos de inspección buscan 0.9 o más en características críticas.

## Ejemplo

Una planta de plásticos inspecciona tapas moldeadas buscando líneas de flujo. Un ingeniero de calidad fija el estándar de diez tapas: seis pasan (P) y cuatro fallan (F). Tres inspectores califican cada tapa dos veces, con un día de diferencia, con las tapas codificadas y revueltas.

| Tapa | Estándar | Inspector A | Inspector B | Inspector C |
| --- | --- | --- | --- | --- |
| 1 | P | P P | P P | P P |
| 2 | F | F F | F F | F F |
| 3 | P | P P | P F | P P |
| 4 | P | P P | P P | P P |
| 5 | F | F F | F P | P P |
| 6 | P | P P | P P | P P |
| 7 | F | F F | F F | F F |
| 8 | P | P F | P P | P P |
| 9 | P | P P | P P | P P |
| 10 | F | F F | F F | F F |

| Evaluación | Coinciden | Porcentaje | IC de 95% | Kappa de Fleiss |
| --- | --- | --- | --- | --- |
| Dentro de A | 9 de 10 | 90% | 55.5% a 99.7% | 0.80 |
| Dentro de B | 8 de 10 | 80% | 44.4% a 97.5% | 0.58 |
| Dentro de C | 10 de 10 | 100% | 74.1% a 100% | 1.00 |
| A contra el estándar | 9 de 10 | 90% | 55.5% a 99.7% | 0.90 |
| B contra el estándar | 8 de 10 | 80% | 44.4% a 97.5% | 0.79 |
| C contra el estándar | 9 de 10 | 90% | 55.5% a 99.7% | 0.78 |
| Entre evaluadores | 7 de 10 | 70% | 34.8% a 93.3% | 0.73 |
| Todos contra el estándar | 7 de 10 | 70% | 34.8% a 93.3% | 0.82 |

Para revisar la fórmula de kappa, toma el valor entre evaluadores: seis calificaciones por tapa, así que P_i = 1 para las siete tapas en las que todos coinciden, y para la tapa 3 (cinco P, una F) P_i = (5×4 + 1×0)/(6×5) = 0.667; las tapas 5 (tres P, tres F) y 8 dan 0.400 y 0.667. Entonces P̄ = 0.873, p_P = 37/60 = 0.617, p_F = 0.383, P̄_e = 0.617² + 0.383² = 0.527 y κ = (0.873 − 0.527)/(1 − 0.527) = 0.73.

```chart
{"type": "bar", "title": "Porcentaje de tapas calificadas en total concordancia con el estándar", "categories": ["Inspector A", "Inspector B", "Inspector C", "Todos los inspectores"], "values": [90, 80, 90, 70], "yLabel": "% de concordancia con el estándar"}
```

Cuando todas las muestras coinciden (el inspector C consigo mismo), el intervalo solo tiene extremo inferior: 74.1% es la cota unilateral de 95%, 0.05 elevado a 1/10, porque un 100% no puede equivocarse por arriba. La kappa de todas las calificaciones contra el estándar, 0.82, empareja cada uno de los seis ensayos (las calificaciones de un inspector a las diez tapas en un intento) con el estándar como si fueran dos evaluadores, calcula la kappa de Fleiss de cada par y promedia las seis.

En StatLab, **Estadísticas › Herramientas de calidad › Análisis de concordancia de atributos** toma las calificaciones, las muestras y los evaluadores en tres columnas, una calificación por fila, con el estándar en una cuarta columna si se conoce; imprime cada tabla de arriba con su intervalo y la kappa de Fleiss, los coeficientes de Kendall cuando las categorías están ordenadas, y la gráfica de la concordancia de cada evaluador con su intervalo.

## Cómo interpretar los resultados

### En palabras sencillas

La inspectora C es constante pero se equivoca en una tapa: aprobó la tapa 5 las dos veces aunque debía rechazarse, así que su idea de una línea de flujo aceptable es más floja que el estándar. Hay que enseñarle las muestras del límite. El inspector B cambió de respuesta en dos tapas, lo que apunta a un defecto difícil de ver o a mala iluminación. El inspector A rechazó una tapa buena una vez, un costo más que un riesgo para el cliente. Pero con solo diez tapas, una coincidencia de 90% podría ser en realidad cualquier cosa entre cerca de 55% y casi 100%, así que un estudio real necesita muchas más piezas.

### Los detalles

- **El inspector C es consistente pero se equivoca en la tapa 5.** Calificar dos veces como buena la misma tapa que falla es un error sistemático, no aleatorio: la idea de C de una línea de flujo aceptable difiere del estándar. Ambas calificaciones son aceptaciones falsas, el tipo de error más costoso (B también aprobó la tapa 5 una vez). Muéstrale a C las muestras límite.
- **El inspector B es inconsistente.** B cambió su veredicto en las tapas 3 y 5 (κ = 0.58 dentro). Eso apunta a un defecto límite difícil de ver, o a las condiciones de iluminación o de observación. Una distancia de inspección y un nivel de luz definidos suelen ayudar.
- **El inspector A hizo un rechazo falso.** Rechazar una vez una tapa buena es un costo, no un escape, pero muestra que la tapa 8 está cerca del límite.
- **Los intervalos son muy anchos.** Con diez tapas, una concordancia de 90% es compatible con cualquier valor entre 55% y 99.7%. Las estimaciones puntuales muestran dónde buscar; no prueban que la inspección sea capaz. Un estudio real necesita muchos más artículos, comúnmente de 30 a 50 o más, con cerca de la mitad cerca del límite.

## Errores comunes

- **Elegir solo artículos obvios.** Los que pasan con claridad y las fallas burdas hacen que todos se vean bien. Incluye artículos cercanos al límite de aceptación.
- **Dejar que los evaluadores reconozcan los artículos.** Si recuerdan su veredicto anterior, la concordancia dentro del evaluador se infla. Codifica, revuelve y separa los ensayos en el tiempo.
- **Reportar solo el porcentaje de concordancia.** Coincidir en artículos mayormente buenos es fácil por azar. Reporta también kappa.
- **Ignorar el tipo de error.** Una aceptación falsa y un rechazo falso tienen costos distintos; cuéntalos por separado.

## Preguntas frecuentes

### ¿Por qué va primero la concordancia dentro del evaluador?

Si un evaluador no puede repetir su propio veredicto, no puede coincidir de forma confiable con nadie más ni con el estándar. La concordancia dentro del evaluador es la versión por atributos de la repetibilidad.

### ¿Y si no hay estándar?

Entonces el estudio solo mide la consistencia: dentro y entre evaluadores. Una concordancia alta sin estándar todavía puede significar que todos se equivocan de forma consistente.

### ¿Puedo usarlo con más de dos categorías?

Sí. La kappa de Fleiss funciona con cualquier número de categorías. Para categorías ordenadas, como calificaciones de 1 a 5, los coeficientes de Kendall toman en cuenta el orden.

### ¿En qué se diferencia de un estudio del sistema de medición por atributos?

Un [estudio del sistema de medición por atributos](learn:attribute-gage-study) usa piezas con valores de referencia medidos y un calibre mecánico pasa/no pasa, y estima el sesgo y la repetibilidad en unidades de medición. El análisis de concordancia de atributos compara los veredictos de las personas en categorías.
