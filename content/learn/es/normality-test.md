---
title: Prueba de normalidad: Anderson-Darling, Ryan-Joiner y KS
description: Cómo probar si tus datos son normales con Anderson-Darling, Ryan-Joiner y Kolmogorov-Smirnov, cómo leer la gráfica de probabilidad y un ejemplo resuelto.
slug: prueba-de-normalidad
category: basic-statistics
tools: stat.basic.normality
related: probability-plot, graphical-summary, normal-distribution-explained, box-cox-transformation, capability-analysis-nonnormal, p-value-explained
updated: 2026-12-03
---

Una **prueba de normalidad** revisa si una columna de datos podría venir de una distribución normal. Combina una **gráfica de probabilidad normal**, donde los datos normales caen sobre una línea recta, con un estadístico de prueba y un valor p. La hipótesis nula es que los datos son normales, así que un valor p pequeño (por lo general menor que 0.05) es evidencia de que no lo son.

## En palabras sencillas

Muchos métodos suponen que tus valores siguen un patrón en forma de campana, donde la mayoría de los valores queda cerca del centro y menos se alejan por igual hacia los dos lados. Esta revisión pregunta si tus datos podrían venir de un patrón así. Grafica los valores de modo que los datos con forma de campana caigan en una línea recta, y da un valor p: la probabilidad de un alejamiento al menos así de grande si los datos de verdad tuvieran forma de campana. Una probabilidad pequeña, por lo común menor que 5 de cada 100, dice que probablemente no la tienen.

## Cuándo usarla

- Antes de un estudio de capacidad con Cp y Cpk basados en la normal, que son muy sensibles a las colas.
- Antes de pruebas e intervalos que suponen normalidad y son sensibles a ella, como la [prueba de 1 varianza](learn:one-variance-test), la prueba F de [2 varianzas](learn:two-variances-test) o los [intervalos de tolerancia](learn:tolerance-intervals).
- Para decidir si transformas los datos (por ejemplo con una [transformación de Box-Cox](learn:box-cox-transformation)) o cambias a un método no paramétrico.
- Para revisar los residuos de un modelo de ANOVA o de regresión.

## Cómo funciona

Las hipótesis son:

- H₀: los datos vienen de una distribución normal.
- H₁: los datos no vienen de una distribución normal.

La media y la desviación estándar se estiman con los datos. Luego cada prueba mide, a su manera, qué tan lejos están los datos de la curva normal con esas estimaciones.

**Gráfica de probabilidad.** Ordena los datos, x₍₁₎ ≤ … ≤ x₍ₙ₎. Asigna a cada valor una posición de graficación, como el rango mediano (i − 0.3)/(n + 0.4), y conviértela en una puntuación normal, el valor z con esa probabilidad acumulada. Grafica los datos contra las puntuaciones normales. Si los datos son normales, los puntos siguen una línea recta cuya pendiente es la desviación estándar. Una curva que sube en el extremo derecho indica una cola larga a la derecha; una forma de S indica colas demasiado cortas o demasiado largas.

**Anderson–Darling (A²).** Compara la distribución acumulada de los datos con la normal ajustada, con peso extra en las colas. Con zᵢ = (x₍ᵢ₎ − x̄)/s y Φ la función de distribución normal estándar:

```formula
A² = −n − (1/n) Σ (2i − 1) [ ln Φ(zᵢ) + ln(1 − Φ(zₙ₊₁₋ᵢ)) ]
```

El valor p usa el ajuste para muestras pequeñas A*² = A²(1 + 0.75/n + 2.25/n²) y la aproximación de D'Agostino y Stephens (1986). Un A² mayor significa peor ajuste.

**Ryan–Joiner (RJ).** La correlación entre los datos ordenados y sus puntuaciones normales bᵢ = Φ⁻¹((i − 0.375)/(n + 0.25)). Los datos normales dan una correlación cercana a 1. RJ es parecida a la prueba de Shapiro–Wilk. Los valores pequeños indican mal ajuste; el valor crítico para n = 20 con α = 0.05 es 0.950.

**Kolmogorov–Smirnov (KS).** La mayor distancia vertical D entre la distribución acumulada empírica y la normal ajustada. Como la media y la desviación estándar se estiman, el valor p debe salir de la distribución de Lilliefors, no de las tablas clásicas de KS. KS es la menos potente de las tres para datos típicos de ingeniería.

## Ejemplo

Una planta química fabrica un pigmento y a cada lote se le mide el hierro traza, en ppm. La ingeniera de calidad quiere calcular la capacidad contra un límite superior de 50 ppm, pero primero revisa la normalidad de los últimos 20 lotes:

| Hierro (ppm) | | | | |
| --- | --- | --- | --- | --- |
| 8.1 | 10.8 | 32.6 | 17.8 | 4.5 |
| 12.0 | 8.3 | 13.1 | 4.6 | 13.9 |
| 13.8 | 30.9 | 14.5 | 16.3 | 4.9 |
| 46.4 | 3.8 | 23.2 | 9.8 | 7.1 |

La media es 14.82 ppm, la mediana 12.55 ppm y la desviación estándar 10.97 ppm. La media queda bastante arriba de la mediana, una primera señal de una cola larga a la derecha.

| Prueba | Estadístico | Valor p |
| --- | --- | --- |
| Anderson–Darling | A² = 1.124 (A*² = 1.172) | 0.0047, se muestra como <0.005 |
| Ryan–Joiner | RJ = 0.912 | menor que 0.01 |
| Kolmogorov–Smirnov | D = 0.212 | cerca de 0.02 (Lilliefors) |

Los valores p de Ryan–Joiner y de Lilliefors salen aquí de 200,000 muestras normales simuladas de tamaño 20 (valor crítico de RJ al 5%: 0.950; de KS al 5%: 0.192).

La gráfica de probabilidad muestra el problema. Los puntos forman una curva, y los tres lotes más altos quedan muy a la derecha de donde los pondría una recta trazada por el centro:

```chart
{"type": "scatter", "title": "Gráfica de probabilidad normal del contenido de hierro", "x": [3.8, 4.5, 4.6, 4.9, 7.1, 8.1, 8.3, 9.8, 10.8, 12.0, 13.1, 13.8, 13.9, 14.5, 16.3, 17.8, 23.2, 30.9, 32.6, 46.4], "y": [-1.821, -1.383, -1.115, -0.91, -0.738, -0.585, -0.444, -0.312, -0.185, -0.061, 0.061, 0.185, 0.312, 0.444, 0.585, 0.738, 0.91, 1.115, 1.383, 1.821], "fit": true, "xLabel": "Hierro (ppm)", "yLabel": "Puntuación normal"}
```

Las impurezas traza suelen ser lognormales: sus logaritmos son normales. Si sacas el logaritmo natural de cada valor y repites la prueba, obtienes A² = 0.209 con p = 0.84, RJ = 0.989 y D = 0.098. Los datos en logaritmo se ajustan bien a una normal, así que la ingeniera puede hacer el estudio de capacidad en escala logarítmica o usar un ajuste lognormal.

## Cómo interpretar los resultados

### En palabras sencillas

Los resultados de hierro no tienen forma de campana (la mayoría de los valores cerca del centro, menos lejos de él): la probabilidad de datos así de cargados a un lado desde un patrón en forma de campana es menor que 5 de cada 1,000. La gráfica muestra cómo: los puntos se doblan en una curva, y los tres lotes más altos quedan muy a la derecha de una línea recta trazada por el centro, una cola larga hacia los valores altos. Las impurezas suelen comportarse así, y tomar el logaritmo de cada valor da una línea recta casi perfecta. Así que para juzgar el hierro contra su límite de 50 ppm, trabaja en la escala logarítmica o usa un modelo cargado a un lado, en lugar de la campana, que subestimaría los lotes altos.

### Los detalles

- **p menor que 0.05**: es poco probable que los datos sean normales. Mira la gráfica de probabilidad para ver cómo se alejan: una cola, ambas colas, un hueco entre dos grupos o unos cuantos valores atípicos.
- **p mayor que 0.05**: la prueba no encontró evidencia contra la normalidad. Eso no prueba que sean normales, sobre todo con menos de unos 20 valores.
- **Confía en la gráfica tanto como en el número.** Con cientos de valores, las pruebas señalan desviaciones demasiado pequeñas para importar. Con 10 valores, se les escapan desviaciones grandes. La gráfica muestra si la desviación está en la parte de la distribución que te interesa, como la cola cerca de un límite de especificación.
- **Si las pruebas no coinciden**, da más peso a Anderson–Darling o Ryan–Joiner. KS reacciona sobre todo al centro de la distribución y a menudo pasa por alto los problemas en las colas.

## Errores comunes

- **Probar datos mezclados.** Dos máquinas o dos turnos en una sola columna pueden dar una forma bimodal que no pasa la prueba, aunque cada grupo por separado sea normal. Separa los grupos primero.
- **Probar datos redondeados.** Los valores registrados en escalones gruesos se amontonan en pocos números y pueden fallar la prueba aunque el proceso sea normal. La [revisión de resolución de datos](learn:chunky-data-check) lo detecta.
- **Quitar "atípicos" hasta que la prueba pase.** Investiga los valores inusuales; no los borres para conseguir un valor p alto.
- **Suponer que toda prueba necesita datos normales.** Las pruebas t y el ANOVA sobre medias toleran una falta moderada de normalidad con tamaños de muestra razonables. Las pruebas e intervalos para varianzas, los intervalos de tolerancia y los índices de capacidad no.

## Preguntas frecuentes

### ¿Cuál es la mejor prueba de normalidad?

Para la mayoría de los datos de ingeniería, Anderson–Darling o Ryan–Joiner (parecida a Shapiro–Wilk). Ambas son más potentes que Kolmogorov–Smirnov. Anderson–Darling detecta especialmente bien los problemas en las colas, que son los que más importan en capacidad y tolerancias.

### ¿Qué significa una línea recta en la gráfica de probabilidad?

Que los datos se dispersan como lo haría una distribución normal. El centro de la línea es la media y su pendiente refleja la desviación estándar. Los puntos que se curvan en un extremo muestran una cola sesgada; unos pocos puntos muy alejados de la línea en los extremos pueden ser valores atípicos.

### Mis datos no pasan la prueba de normalidad. ¿Ahora qué?

Primero busca una razón: grupos mezclados, redondeo, valores atípicos o un límite natural como el cero. Si el proceso es asimétrico por naturaleza, usa una transformación (logaritmo o Box-Cox), ajusta una distribución mejor con la [identificación de distribución individual](learn:individual-distribution-identification) o usa un método no paramétrico.

### ¿Cuántos valores necesito para una prueba de normalidad?

Al menos 20 para una respuesta con sentido; 50 o más para detectar con confianza una asimetría moderada. Con menos de 20, apóyate sobre todo en el conocimiento del proceso y en la gráfica.
