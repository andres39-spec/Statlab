---
title: Prueba de los signos de 1 muestra: probar una mediana
description: Cómo la prueba de los signos revisa una mediana contando valores arriba y abajo de ella, con valor p binomial exacto, intervalo para la mediana y un ejemplo.
slug: prueba-de-los-signos
category: hypothesis-tests
tools: stat.nonparametrics.sign
related: wilcoxon-signed-rank-test, one-sample-t-test, normality-test, graphical-summary, mann-whitney-test, choosing-a-hypothesis-test
updated: 2026-12-02
---

La **prueba de los signos de 1 muestra** revisa si la mediana de una población difiere de un valor declarado. Solo cuenta cuántas observaciones quedan arriba y abajo de ese valor; bajo la hipótesis nula ambos lados son igual de probables, así que el conteo sigue una distribución binomial con p = 0.5. Como solo usa los signos, casi no hace supuestos sobre la forma de los datos y no la alteran los valores atípicos.

## En palabras sencillas

La prueba de signos revisa si la mediana, el valor de en medio con la mitad de los datos arriba y la mitad abajo, difiere de un valor fijado. Simplemente cuenta cuántos valores caen arriba y abajo de ese valor, como contar águilas y soles para juzgar si una moneda es justa. Como solo usa arriba o abajo, no le importa la forma de los datos ni unas cuantas lecturas extremas.

## Cuándo usarla

- Los datos son claramente asimétricos o tienen valores atípicos, y la muestra es demasiado pequeña para confiar en la [prueba t de 1 muestra](learn:one-sample-t-test).
- El requisito habla de una mediana o un valor típico, no de una media.
- Los datos son ordinales (calificaciones, grados) o se registran con un límite, como valores reportados como "debajo del límite de detección".
- Con datos pareados, aplícala a las diferencias: entonces prueba si la diferencia mediana es cero.
- Si los datos son más o menos simétricos, la prueba de [Wilcoxon de 1 muestra](learn:wilcoxon-signed-rank-test) usa más información y tiene más potencia.

## Cómo funciona

Sea η la mediana de la población y η₀ el valor declarado.

- H₀: η = η₀.
- H₁: η ≠ η₀, o η > η₀, o η < η₀.

Cuenta los valores arriba de η₀ (S₊) y abajo (S₋). Los valores exactamente iguales a η₀ no tienen signo y se descartan, así que el tamaño efectivo de muestra es n = S₊ + S₋. Bajo H₀, S₊ sigue una distribución binomial con n ensayos y probabilidad 0.5. Para H₁: η < η₀, deberían quedar pocos valores arriba de η₀:

```formula
valor p = P(S₊ ≤ s₊) = Σ_{k=0}^{s₊} C(n, k) · 0.5ⁿ
```

Para H₁: η > η₀ el valor p es P(S₊ ≥ s₊), y en una prueba bilateral es el doble de la cola más pequeña. Este artículo usa el valor p binomial exacto. Con n grande también es común una aproximación normal: z = (S₊ ± 0.5 − n/2)/√(n/4), donde el 0.5 es una corrección por continuidad hacia n/2.

**Intervalo de confianza para la mediana.** Ordena los N valores. El intervalo del k-ésimo valor más pequeño al k-ésimo más grande cubre la mediana con confianza 1 − 2 × P(B ≤ k − 1), donde B es binomial con N ensayos y p = 0.5. Elige la k más grande cuya confianza siga siendo al menos el nivel que quieres. Como k es un número entero, la confianza alcanzada suele quedar arriba del nivel nominal.

Supuestos: observaciones independientes de una distribución continua. Ningún supuesto sobre la forma.

## Ejemplo

Un taller de maquinado cambia a un inserto nuevo tipo wiper para el torneado de acabado. El plano pide una rugosidad superficial de Ra 0.8 µm, y el taller quiere evidencia de que la pieza típica ahora está mejor que eso. Los valores de rugosidad son asimétricos: la mayoría de las piezas salen lisas, pero de vez en cuando una marca de viruta da una lectura alta. Un inspector mide 16 piezas, en µm:

| Ra (µm) | | | | | | | |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.62 | 0.71 | 0.58 | 0.80 | 0.66 | 1.24 | 0.69 | 0.74 |
| 0.55 | 0.83 | 0.63 | 0.77 | 0.68 | 0.97 | 0.60 | 0.72 |

```chart
{"type": "run", "title": "Rugosidad superficial de 16 piezas contra 0.80 µm", "y": [0.62, 0.71, 0.58, 0.80, 0.66, 1.24, 0.69, 0.74, 0.55, 0.83, 0.63, 0.77, 0.68, 0.97, 0.60, 0.72], "center": 0.8, "xLabel": "Pieza", "yLabel": "Ra (µm)"}
```

Prueba H₀: η = 0.80 contra H₁: η < 0.80 con α = 0.05.

- Arriba de 0.80: 3 piezas (0.83, 0.97, 1.24). Abajo: 12. Iguales: 1 (se descarta). Así que n = 15 y S₊ = 3.
- Valor p = P(S₊ ≤ 3 | n = 15, p = 0.5) = 0.018.
- Mediana de la muestra: 0.70 µm.
- Cota superior unilateral para la mediana, con los 16 valores: el 12.º valor más pequeño, 0.77 µm, con confianza 1 − P(B ≤ 4) = 96.2%.
- Intervalo bilateral: del 4.º valor más pequeño al 4.º más grande, 0.62 a 0.80 µm, con confianza alcanzada de 97.9% (el siguiente par más angosto solo llega a 92.3%).
- En StatLab, Estadísticas › No paramétricas › Prueba de los signos de 1 muestra da los intervalos bilaterales sea cual sea la alternativa: 0.63 a 0.77 µm al 92.3%, 0.62 a 0.80 µm al 97.9% y, entre ellos, interpolado al 95%, 0.628 a 0.777 µm.

Como comparación, una prueba t de 1 muestra unilateral con los mismos datos da p = 0.080, y una prueba de Anderson–Darling rechaza la normalidad (p = 0.016). La única lectura de 1.24 µm infla la desviación estándar y debilita la prueba t; la prueba de los signos solo la ve como "arriba".

## Cómo interpretar los resultados

### En palabras sencillas

Solo 3 de las 15 piezas que difieren de 0.8 leen arriba, y 12 abajo. El valor p, la probabilidad de tan pocas arriba si la rugosidad del medio fuera en realidad 0.8, es 0.018, así que la pieza típica con el inserto nuevo es más lisa que 0.8 micrómetros; el valor de en medio es a lo mucho unos 0.77, algo que atraparían unos 96 de cada 100 estudios así. Pero 3 de 16 piezas todavía leen arriba de 0.8. Si el límite del plano aplica a cada pieza, la lectura rugosa ocasional sigue siendo un problema: busca su causa, como el control de viruta o el filo del inserto.

### Los detalles

- **El valor p** de 0.018 está debajo de 0.05: la rugosidad mediana con el inserto nuevo es menor que Ra 0.8 µm.
- **La cota superior** dice que la mediana es cuando mucho 0.77 µm con alrededor de 96% de confianza. Esa es la afirmación que el taller puede hacer.
- **La mediana no lo es todo.** Tres de 16 piezas (19%) quedaron arriba de 0.8 µm. Si el límite del plano aplica a cada pieza, el taller todavía tiene un problema con las lecturas altas ocasionales. Busca qué las causa (control de viruta, estado del filo del inserto) en lugar de fijarte solo en la mediana.
- **¿Por qué no la prueba t?** Los datos son asimétricos con un atípico, y la prueba t responde una pregunta sobre la media, que el atípico jala hacia arriba. Para "¿la pieza típica está mejor que 0.8?", la mediana es la medida correcta.

## Errores comunes

- **Usar la prueba de los signos cuando bastaría una t o una de Wilcoxon.** La prueba de los signos desecha el tamaño de cada desviación, así que con datos simétricos necesita más piezas para la misma potencia.
- **Dejar en el conteo los valores iguales a η₀.** No tienen signo; descártalos y reduce n.
- **Leer un resultado sobre la mediana como una afirmación sobre cada pieza.** Una mediana debajo del límite todavía permite una buena parte de piezas arriba de él.
- **Usar la aproximación normal con n pequeña.** Con menos de unos 20 valores no empatados, usa el valor p binomial exacto.

## Preguntas frecuentes

### ¿Qué diferencia hay entre la prueba de los signos y la de rangos con signo de Wilcoxon?

Ambas prueban una mediana. La prueba de los signos solo usa si cada valor está arriba o abajo de η₀. La de Wilcoxon también usa los rangos de las distancias a η₀, así que es más potente, pero supone que la distribución es simétrica alrededor de su mediana.

### ¿Qué pasa con los valores iguales a la mediana hipotética?

Se descartan de la prueba, porque no favorecen a ningún lado. El tamaño de muestra para el cálculo binomial es el número de valores arriba más el número de valores abajo.

### ¿Puedo usar la prueba de los signos con datos pareados?

Sí. Calcula la diferencia de cada par y prueba si la diferencia mediana es cero. Es una alternativa robusta a la [prueba t pareada](learn:paired-t-test).

### ¿Por qué el nivel de confianza del intervalo de la mediana no es exactamente 95%?

Los límites del intervalo son valores reales de los datos, y la confianza de cada par de rangos sale de la distribución binomial en escalones. El intervalo reportado es el más angosto que alcanza al menos la confianza pedida.
