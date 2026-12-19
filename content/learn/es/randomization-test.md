---
title: Prueba de aleatorización (prueba de permutación) para dos grupos
description: Cómo una prueba de aleatorización compara dos grupos revolviendo las etiquetas, cómo se calcula el valor p de permutación exacto y muestreado, con ejemplo.
slug: prueba-de-aleatorizacion
category: hypothesis-tests
tools: stat.resampling.randomization
related: bootstrap-two-sample, bootstrap-one-sample, two-sample-t-test, mann-whitney-test, p-value-explained
updated: 2026-12-02
---

Una **prueba de aleatorización**, también llamada prueba de permutación, pregunta si la diferencia entre dos grupos es mayor de lo que produciría por sí sola la asignación aleatoria de unidades a los grupos. Si el tratamiento no tuviera efecto, las etiquetas de grupo serían arbitrarias: cualquier otra división de los mismos valores en dos grupos habría sido igual de probable. La prueba calcula la diferencia para cada división posible, o para muchas al azar, y el **valor p de permutación** es la proporción de divisiones que dan una diferencia al menos tan grande como la observada. No necesita una distribución normal ni una fórmula para el error estándar.

## En palabras sencillas

Si un tratamiento nuevo no hiciera diferencia, las etiquetas "viejo" y "nuevo" en tus resultados serían arbitrarias, como si se hubieran repartido al azar. Una prueba de aleatorización toma esa idea al pie de la letra: vuelve a barajar las etiquetas sobre los mismos valores de todas las formas posibles, o de muchas formas al azar, y cuenta qué tan seguido los grupos barajados difieren tanto como los reales. Si eso es raro, las etiquetas, y por lo tanto el tratamiento, probablemente importan. No supone nada sobre la forma de los datos.

## Cuándo usarla

- Las unidades se asignaron al azar a los dos tratamientos, como en una comparación diseñada de dos recubrimientos, ajustes o materiales.
- Las muestras son pequeñas y dudas de la normalidad en la que se apoya la [prueba t de 2 muestras](learn:two-sample-t-test), por ejemplo por un valor largo.
- Quieres probar un estadístico que las pruebas estándar no cubren, como una diferencia de medianas o de medias recortadas.

La [prueba de Mann-Whitney](learn:mann-whitney-test) es una prueba de aleatorización sobre rangos. Para estimar qué tan grande es la diferencia, con un intervalo de confianza, usa el [bootstrap de 2 muestras](learn:bootstrap-two-sample).

## Cómo funciona

Con n_A valores en el grupo A y n_B en el grupo B:

1. Calcula el estadístico observado, por ejemplo D = x̄_B − x̄_A.
2. Junta los n_A + n_B valores. Divídelos en un grupo de n_B y otro de n_A de todas las formas posibles y calcula D en cada división. Hay C(n_A + n_B, n_B) divisiones.
3. El valor p bilateral es la proporción de divisiones con |D| al menos tan grande como el |D| observado:

```formula
p = (número de divisiones con |D*| ≥ |D_obs|) / C(n_A + n_B, n_B)
```

Este es el valor p **exacto**. Cuando hay demasiadas divisiones para listarlas, toma en su lugar un número grande R de revoltijos al azar, con una semilla registrada. El valor p muestreado tiene entonces un error estándar de Monte Carlo de alrededor de √(p(1 − p)/R).

La lógica descansa en la asignación aleatoria: bajo la hipótesis nula, la división observada es solo una de las igualmente probables. Con datos observacionales, como dos máquinas que no se asignaron al azar, el mismo cálculo sigue siendo una revisión útil, pero la conclusión es sobre los dos grupos, no sobre una causa.

## Ejemplo

Una planta prueba un recubrimiento de piso nuevo (B) contra el actual (A). Dieciséis probetas de acero se recubren, ocho con cada uno, asignadas por sorteo, y luego pasan por un equipo de abrasión durante 1,000 ciclos. Pérdida de peso (mg), menos es mejor:

| Recubrimiento | Pérdida de peso (mg) |
| --- | --- |
| A (actual) | 14.0, 15.3, 12.9, 10.7, 12.2, 10.4, 14.3, 20.9 |
| B (nuevo) | 9.5, 9.1, 12.7, 12.2, 11.4, 8.3, 10.9, 13.6 |

Las medias son 13.84 mg (A) y 10.96 mg (B), así que D = −2.875 mg. El recubrimiento A tiene un valor alto, 20.9 mg, y una desviación estándar de 3.33 mg contra 1.87 de B.

Hay C(16, 8) = 12,870 formas de dividir los 16 valores en dos grupos de ocho, pocas como para listarlas todas:

```chart
{"type": "bar", "title": "Diferencia de medias en las 12,870 divisiones, B − A", "categories": ["< −4", "−4 a −3", "−3 a −2", "−2 a −1", "−1 a 0", "0 a 1", "1 a 2", "2 a 3", "3 a 4", "≥ 4"], "values": [3, 168, 1069, 2360, 2795, 2804, 2389, 1096, 182, 4], "yLabel": "Número de divisiones"}
```

| Método | Divisiones contadas | P (bilateral) |
| --- | --- | --- |
| Exacto, las 12,870 divisiones | 506 a 2.875 o más de distancia | 0.039 |
| Muestreado, 10,000 revoltijos al azar, semilla 2026 | 403 | 0.040 |
| t de 2 muestras de Welch, para comparar | | 0.056 |

La versión muestreada usó `numpy.random.default_rng(2026)`; su error estándar de Monte Carlo es de unos 0.002, así que coincide con el valor exacto. El valor p unilateral, para B menor que A, es exactamente la mitad: 253 divisiones, p = 0.020.

## Cómo interpretar los resultados

### En palabras sencillas

El recubrimiento nuevo perdió en promedio 2.9 mg menos. De las 12,870 formas de dividir las 16 probetas en dos grupos de ocho, solo 506 separan tanto a los grupos, así que el valor p, la probabilidad de una diferencia así de grande si el recubrimiento no hiciera diferencia, es 0.039. Eso queda debajo del umbral usual de 5%, pero no por mucho. Una probeta con el recubrimiento actual perdió 20.9 mg, mucho más que las demás; revísala por un problema de preparación. La prueba no dice qué tan grande podría ser el ahorro, así que antes de cambiar, haz una prueba más grande y estima el tamaño de la mejora.

### Los detalles

- **El recubrimiento nuevo se desgasta menos.** Solo 3.9% de las asignaciones aleatorias posibles dan una diferencia de 2.9 mg o más en cualquier dirección, así que el azar por sí solo es una explicación poco probable al nivel de 5%.
- **La prueba t está menos segura aquí.** Su valor p, 0.056, sube por la probeta de 20.9 mg, que infla la desviación estándar del grupo A. La prueba de aleatorización usa la misma diferencia de medias pero toma su distribución de referencia de los propios datos.
- **El resultado está en el límite de cualquier forma.** p = 0.039 no es abrumador. Antes de cambiar de recubrimiento, revisa si la probeta de 20.9 mg tuvo un problema de preparación y considera una segunda prueba más grande.
- **El tamaño del efecto necesita un intervalo.** La prueba de aleatorización solo da un valor p. Un [bootstrap de 2 muestras](learn:bootstrap-two-sample) o un intervalo t mostraría qué tan grande podría ser la reducción.
- **Consulta [qué significa un valor p](learn:p-value-explained)** para ver lo que 0.039 quiere decir y lo que no.
- **Lo que imprime StatLab.** Estadísticas › Remuestreo › Prueba de aleatorización cuenta aquí de forma predeterminada las 12,870 divisiones, porque son pocas: 506, p = 0.039. Si le pides mezclas al azar, con la semilla 2026, da 403 de 10,000, p = 0.040, con su error estándar; con A como primera muestra y la alternativa “mayor que”, el conteo exacto es 253.

## Errores comunes

- **Revolver cuando las unidades no son intercambiables.** Si todas las probetas de A se recubrieron el lunes y las de B el viernes, las etiquetas no son arbitrarias bajo la nula y la prueba revisa otra cosa.
- **Ignorar el pareo.** Con datos pareados, revuelve el signo de cada diferencia dentro de su par, no las etiquetas de grupo.
- **No reportar la semilla ni el número de revoltijos** en una prueba muestreada, o no decir que la prueba fue exacta.
- **Reportar p = 0 en una prueba muestreada.** Si ningún revoltijo supera el valor observado, reporta p < 1/R, o usa (k + 1)/(R + 1).
- **Probar otro estadístico después de ver los datos.** Elige el estadístico, diferencia de medias o de medianas, antes de la prueba.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una prueba de aleatorización y una prueba de permutación?

El cálculo es el mismo. "Prueba de aleatorización" subraya que la justificación viene de la asignación aleatoria del experimento; "prueba de permutación" es el nombre más general del mismo cálculo.

### ¿Uso el valor p exacto o el muestreado?

El exacto cuando el número de divisiones es manejable, hasta unos cuantos millones. Si no, muestrea 10,000 revoltijos o más con una semilla registrada; la respuesta quedará dentro de un error de Monte Carlo que puedes declarar.

### ¿Cómo se relaciona la prueba de aleatorización con la prueba t?

Las dos comparan la diferencia observada con lo que daría el azar. La prueba t usa una distribución teórica que supone datos normales; la prueba de aleatorización construye la distribución a partir de los datos. Con datos bien portados dan valores p parecidos, como señaló R. A. Fisher al presentar la idea en The Design of Experiments.

### ¿Puedo usar una prueba de aleatorización con más de dos grupos?

Sí. Revuelve las etiquetas entre todos los grupos y usa un estadístico como la F del ANOVA; el valor p es la proporción de revoltijos con F al menos tan grande como la observada.
