---
title: Gráfica EWMA: cómo funcionan λ y L, con límites variables
description: Cómo la gráfica de control EWMA pondera los datos pasados con λ, fija límites que cambian en el tiempo con L y detecta una deriva pequeña en un baño de niquelado.
slug: grafica-ewma
category: control-charts
tools: stat.control-charts.time-weighted.ewma
related: cusum-chart, moving-average-chart, individuals-chart, mewma-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica EWMA** (promedio móvil ponderado exponencialmente) muestra un promedio acumulado en el que cada observación nueva recibe un peso λ y todos los datos anteriores juntos reciben un peso 1 − λ. Los valores viejos se desvanecen poco a poco en lugar de desaparecer de golpe. Como el estadístico graficado promedia muchas observaciones, sus límites son angostos, y la gráfica detecta corrimientos pequeños y sostenidos de la media mucho antes que una gráfica de individuos.

## En palabras sencillas

Una gráfica EWMA grafica un promedio móvil en el que cada nueva lectura cuenta un poco y las lecturas viejas se desvanecen poco a poco, como un recuerdo que se debilita con el tiempo. Como cada punto mezcla muchas lecturas, las subidas y bajadas ordinarias se cancelan en buena parte, y sus límites pueden quedar cerca del objetivo. Eso le permite detectar un corrimiento pequeño y duradero del promedio mucho antes que una gráfica de lecturas individuales.

## Cuándo usarla

- Graficas valores individuales o medias de subgrupos y los corrimientos que importan son pequeños: de 0.5 a 1.5 desviaciones estándar.
- Los cambios suelen ser graduales: agotamiento, desgaste, contaminación lenta, deriva de un sensor.
- Los datos no son del todo normales. El promedio hace que el estadístico EWMA sea casi normal aunque los valores sueltos sean algo asimétricos.

Para sobresaltos grandes y repentinos, una [gráfica de individuos](learn:individuals-chart) es más rápida y fácil de leer; muchas plantas usan ambas. La [gráfica CUSUM](learn:cusum-chart) tiene una potencia parecida para corrimientos pequeños; la [gráfica de promedio móvil](learn:moving-average-chart) es más sencilla pero menos eficiente. Para varias variables correlacionadas a la vez, consulta la [gráfica MEWMA](learn:mewma-chart).

## Cómo funciona

Parte de la media del proceso μ₀ (un objetivo o la media de una base estable) y de la desviación estándar a corto plazo σ (para valores individuales, MR̄/1.128 de un periodo estable). Elige el peso λ (entre 0 y 1) y el ancho de los límites L. Luego, con z₀ = μ₀:

```formula
zᵢ = λxᵢ + (1 − λ)zᵢ₋₁
```

La varianza de zᵢ crece con i y se estabiliza en λ/(2 − λ) veces la varianza de x. Los límites la siguen:

```formula
LCSᵢ = μ₀ + Lσ √( λ/(2 − λ) · [1 − (1 − λ)²ⁱ] )
LCIᵢ = μ₀ − Lσ √( λ/(2 − λ) · [1 − (1 − λ)²ⁱ] )
```

Después de unos cuantos puntos el corchete queda cerca de 1 y los límites se vuelven constantes en μ₀ ± Lσ√(λ/(2 − λ)). Para medias de subgrupos, reemplaza σ por σ/√n.

Una λ pequeña (0.05 a 0.1) da memoria larga y la mejor sensibilidad a corrimientos muy pequeños; una λ mayor (0.2 a 0.4) reacciona más rápido a corrimientos más grandes. Con λ = 1, la EWMA es simplemente una gráfica de individuos. Un valor habitual es λ = 0.2 con L = 3. En una simulación de 40,000 corridas, esa pareja dio una longitud promedio de corrida en control de unos 560 puntos y detectó un corrimiento sostenido de 1σ después de unos 10 puntos en promedio; una gráfica de individuos con la prueba 1 necesita unos 44.

Usa solo la prueba 1. Los valores EWMA consecutivos están muy correlacionados por diseño, así que las rachas y los patrones de zonas de las [pruebas de causas especiales](learn:special-cause-tests) no tienen su significado habitual. El [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc324.htm) describe la misma gráfica.

## Ejemplo

Una línea de niquelado electrolítico mantiene su baño en 80.0 g/L de níquel. Un técnico titula una muestra dos veces por turno. Con un mes estable, σ = MR̄/1.128 = 1.2 g/L. El equipo usa λ = 0.2 y L = 3, así que los límites se estabilizan en 80.0 ± 3 × 1.2 × √(0.2/1.8) = 80.0 ± 1.2 g/L. Los últimos 20 análisis (g/L):

| 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 80.1, 80.5, 80.6, 81.4, 78.7 | 79.4, 79.4, 78.6, 81.3, 79.2 | 79.5, 80.5, 79.3, 79.9, 79.2 | 80.1, 79.0, 77.4, 78.0, 78.1 |

- z₁ = 0.2 × 80.1 + 0.8 × 80.0 = 80.020. Sus límites son 80.0 ± 3 × 1.2 × √(0.2/1.8 × (1 − 0.8²)) = 80.0 ± 0.72.
- z₂ = 0.2 × 80.5 + 0.8 × 80.020 = 80.116, con límites 80.0 ± 0.92.
- z₂₀ = 78.767, con límites 80.0 ± 1.20, así que el LCI es 78.800.

```chart
{"type": "control", "title": "Gráfica EWMA de la concentración de níquel", "y": [80.02, 80.116, 80.213, 80.45, 80.1, 79.96, 79.848, 79.598, 79.939, 79.791, 79.733, 79.886, 79.769, 79.795, 79.676, 79.761, 79.609, 79.167, 78.934, 78.767], "center": 80.0, "ucl": [80.72, 80.922, 81.031, 81.095, 81.134, 81.158, 81.173, 81.183, 81.189, 81.193, 81.196, 81.197, 81.198, 81.199, 81.199, 81.2, 81.2, 81.2, 81.2, 81.2], "lcl": [79.28, 79.078, 78.969, 78.905, 78.866, 78.842, 78.827, 78.817, 78.811, 78.807, 78.804, 78.803, 78.802, 78.801, 78.801, 78.8, 78.8, 78.8, 78.8, 78.8], "xLabel": "Análisis", "yLabel": "EWMA del níquel (g/L)"}
```

La EWMA cruza su límite inferior en el análisis 20. En una gráfica de individuos con límites de 76.4 a 83.6 g/L, ninguno de los 20 valores queda fuera, y ninguna de las ocho pruebas se ha activado. Los análisis 13 a 20 promedian 78.9 g/L, unas 0.9σ abajo del objetivo. Un diseño nuevo de racks introducido esa semana sacaba más solución del tanque en cada ciclo, y las adiciones de níquel no se habían aumentado en la misma medida. Se subió la tasa de reposición.

## Cómo interpretar los resultados

### En palabras sencillas

El promedio móvil cruzó su línea inferior en el análisis 20. Ninguno de los 20 análisis individuales se salió de lo ordinario por sí solo, y ninguna regla se activó en la gráfica de valores individuales. Los últimos ocho análisis promedian 78.9 g/L, unos 1.1 g/L debajo del objetivo de 80.0, un corrimiento pequeño que las lecturas individuales esconden. La causa fue un nuevo diseño de rack que sacaba más solución del tanque, así que se aumentaron las adiciones de níquel para compensar. Después de una corrección así, reinicia el promedio móvil en el objetivo para que las lecturas viejas dejen de jalarlo.

### Los detalles

- **Un punto fuera de los límites** indica que el promedio ponderado reciente se movió. El corrimiento pudo empezar varios puntos antes; busca hacia atrás dónde empezó la tendencia de la EWMA.
- **La dirección de la EWMA dice mucho.** Una pendiente constante hacia un límite es una deriva; un salto seguido de una meseta es un cambio de nivel.
- **Los picos aislados se amortiguan.** Un valor malo mueve la EWMA solo λ veces su desviación, así que mantén una gráfica de individuos para los sobresaltos grandes.
- **Después de una señal y una corrección**, reinicia la EWMA en μ₀ para que los datos viejos ya no la jalen.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica EWMA con Objetivo 80.0, σ 1.2, λ 0.2 y L 3 da estos valores de z y límites; marca el análisis 20 (z 78.767 contra el límite inferior 78.80008) y dibuja los límites abriéndose desde 80.0 ± 0.72.

## Errores comunes

- **Usar los límites asintóticos desde el primer punto.** Los primeros valores EWMA varían menos, así que los límites exactos empiezan más angostos; usar los límites asintóticos anchos desde el inicio hace más difícil ver los corrimientos tempranos.
- **Estimar σ con los valores EWMA.** σ debe describir las observaciones individuales, no las suavizadas.
- **Aplicar reglas de rachas.** Una EWMA suave se queda de forma natural muchos puntos del mismo lado de la línea central.
- **Elegir λ y L después de ver los datos.** Elígelos antes de graficar, según el tamaño de corrimiento que necesitas detectar.

## Preguntas frecuentes

### ¿Cómo elijo λ y L?

Decide el corrimiento más pequeño que vale la pena detectar. Para corrimientos de alrededor de 1σ, una λ entre 0.1 y 0.2 con L cerca de 3 (o un poco menos con λ = 0.1) es una elección común. Una λ más pequeña sirve para corrimientos más pequeños. Las tablas publicadas y las simulaciones dan las longitudes promedio de corrida para cada pareja.

### ¿Por qué los límites se ensanchan al principio?

El primer valor EWMA es casi todo el valor inicial μ₀, así que varía poco. Conforme entran más observaciones, la varianza de zᵢ crece hasta su valor estable, y los límites se ensanchan con ella.

### ¿Qué diferencia hay entre EWMA y CUSUM?

Las dos acumulan evidencia en el tiempo y detectan bien los corrimientos pequeños. La EWMA grafica una estimación suavizada de la media actual, que es fácil de interpretar. La [CUSUM](learn:cusum-chart) acumula desviaciones más allá de una holgura y está un poco mejor afinada para un tamaño de corrimiento específico.

### ¿Puedo usar EWMA con subgrupos?

Sí. Usa las medias de los subgrupos como xᵢ y σ/√n en la fórmula de los límites, con σ la desviación estándar dentro de los subgrupos.
