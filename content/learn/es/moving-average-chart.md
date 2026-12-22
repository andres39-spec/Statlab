---
title: Gráfica de promedio móvil: detecta corrimientos pequeños
description: Cómo la gráfica de promedio móvil promedia los últimos w valores para detectar corrimientos pequeños, por qué sus primeros límites son más anchos y un ejemplo lácteo.
slug: grafica-de-promedio-movil
category: control-charts
tools: stat.control-charts.time-weighted.moving-average
related: ewma-chart, cusum-chart, individuals-chart, i-mr-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica de promedio móvil** muestra, en cada momento, el promedio de las w observaciones más recientes, llamado amplitud o tramo. Promediar suaviza el ruido de punto a punto, así que los límites de la gráfica son más estrechos que los de una gráfica de individuos y detecta antes los corrimientos pequeños y sostenidos de la media. Cada punto graficado comparte w − 1 valores con el anterior, por eso la gráfica se lee distinto de una gráfica de Shewhart.

## En palabras sencillas

Una gráfica de promedio móvil muestra, en cada punto, el promedio de las últimas lecturas, como los últimos cuatro lotes. Promediar suaviza las subidas y bajadas ordinarias, así que sus líneas pueden quedar más cerca del objetivo que en una gráfica de lecturas individuales, y nota antes un corrimiento pequeño y duradero. Como cada punto comparte la mayoría de sus lecturas con el anterior, los puntos vecinos se parecen, así que júzgala por los puntos más allá de las líneas, no por rachas.

## Cuándo usarla

- Mides un valor a la vez (un resultado por lote, por hora o por día), y los corrimientos que importan son pequeños, de 1 a 1.5σ.
- El proceso cambia en escalones o derivas lentas más que en sobresaltos de un solo punto.
- Quieres algo más fácil de explicar que una CUSUM: "el promedio de los últimos cuatro lotes" no necesita teoría.

Para sobresaltos grandes y repentinos, la [gráfica de individuos](learn:individuals-chart) reacciona más rápido. Para corrimientos pequeños, la [gráfica EWMA](learn:ewma-chart) y la [gráfica CUSUM](learn:cusum-chart) suelen ser más eficientes, porque ponderan los datos con más suavidad; la de promedio móvil es la más sencilla de las tres gráficas ponderadas en el tiempo.

## Cómo funciona

Elige una amplitud w (de 3 a 5 es lo común). Para la observación i:

```formula
Mᵢ = (xᵢ + xᵢ₋₁ + … + xᵢ₋w₊₁) / w     para i ≥ w
Mᵢ = (x₁ + … + xᵢ) / i                 para i < w
```

La línea central es la media del proceso μ₀ (un objetivo o la media de una base estable). Un promedio de k valores independientes tiene desviación estándar σ/√k, así que los límites son

```formula
LCSᵢ = μ₀ + 3σ / √mín(i, w)    LCIᵢ = μ₀ − 3σ / √mín(i, w)
```

Los primeros w − 1 puntos promedian menos valores y tienen límites más anchos. σ es la desviación estándar a corto plazo de los valores individuales, por lo general MR̄/1.128 de una [gráfica I-MR](learn:i-mr-chart) de un periodo estable.

Usa solo la prueba 1 (un punto fuera de los límites). Los promedios móviles consecutivos comparten casi todos sus datos, así que están muy correlacionados, y las rachas o patrones de zonas aparecen por construcción. Las [pruebas de causas especiales](learn:special-cause-tests) basadas en rachas no aplican.

## Ejemplo

Una planta lechera estandariza la leche a 3.00% de grasa para un contrato con un cliente. Cada lote de silo se analiza una vez. La gráfica I-MR del mes pasado, en un periodo estable, dio μ₀ = 3.000% y σ = MR̄/1.128 = 0.030%. La planta grafica un promedio móvil con amplitud w = 4. Los resultados de grasa de 20 lotes (%):

| Lotes 1–5 | 6–10 | 11–15 | 16–20 |
| --- | --- | --- | --- |
| 2.998, 2.970, 3.027, 2.987, 3.042 | 2.956, 3.014, 2.999, 3.022, 2.975 | 3.008, 3.046, 2.966, 2.987, 3.031 | 3.018, 3.081, 3.020, 3.025, 3.065 |

- Lote 1: M₁ = 2.998, límites 3.000 ± 3 × 0.030 / √1 = 2.910 a 3.090.
- Lote 2: M₂ = (2.998 + 2.970)/2 = 2.984, límites 3.000 ± 0.0636.
- Lote 3: M₃ = 2.9983, límites 3.000 ± 0.052.
- Del lote 4 en adelante: límites 3.000 ± 3 × 0.030 / 2 = 2.955 a 3.045.
- Lote 20: M₂₀ = (3.081 + 3.020 + 3.025 + 3.065)/4 = 3.0478.

```chart
{"type": "control", "title": "Gráfica de promedio móvil de la grasa de la leche, amplitud 4", "y": [2.998, 2.984, 2.9983, 2.9955, 3.0065, 3.003, 2.9997, 3.0027, 2.9977, 3.0025, 3.001, 3.0127, 2.9988, 3.0017, 3.0075, 3.0005, 3.0293, 3.0375, 3.036, 3.0477], "center": 3.0, "ucl": [3.09, 3.0636, 3.052, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045, 3.045], "lcl": [2.91, 2.9364, 2.948, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955, 2.955], "xLabel": "Lote", "yLabel": "Promedio móvil de grasa (%)"}
```

El promedio móvil cruza el límite superior en el lote 20. Para comparar, estos son los mismos valores en una gráfica de individuos con límites de 3.000 ± 0.090:

```chart
{"type": "control", "title": "Gráfica de individuos de la grasa de la leche", "y": [2.998, 2.97, 3.027, 2.987, 3.042, 2.956, 3.014, 2.999, 3.022, 2.975, 3.008, 3.046, 2.966, 2.987, 3.031, 3.018, 3.081, 3.02, 3.025, 3.065], "center": 3.0, "ucl": 3.09, "lcl": 2.91, "xLabel": "Lote", "yLabel": "Grasa (%)"}
```

Ningún lote queda fuera de los límites de individuos, y ninguna de las ocho pruebas se ha activado en el lote 20. Aun así, los lotes 16 a 20 promedian 3.042%, unas 1.4σ arriba del objetivo. El sensor de densidad del estandarizador se había recalibrado después del lote 15 con un valor de referencia equivocado, así que la línea dejaba crema de más en la leche. Se volvió a calibrar el sensor.

## Cómo interpretar los resultados

### En palabras sencillas

El promedio de cuatro lotes cruzó la línea superior en el lote 20, aunque ningún lote por sí solo salió de lo ordinario. Los lotes 16 a 20 promedian 3.042% de grasa, arriba del objetivo de 3.00%, un corrimiento pequeño que las lecturas individuales esconden. La causa fue un sensor de densidad recalibrado después del lote 15 con un valor de referencia equivocado, así que se quedaba crema de más en la leche; se recalibró de nuevo. Mira hacia atrás los últimos cuatro lotes para ver cuándo empezó un corrimiento, y vigila también los valores individuales, porque un pico aislado se diluye en el promedio.

### Los detalles

- **Un punto fuera de los límites** indica que el promedio reciente se movió: un corrimiento de la media que empezó hasta w puntos antes. Revisa las últimas w observaciones para encontrar el inicio.
- **No leas rachas.** Es normal ver varios puntos seguidos de un lado aunque no haya cambio, porque cada punto reutiliza los datos anteriores.
- **La señal llega tarde ante un cambio repentino**, hasta w puntos, y un pico aislado se diluye entre w. Ten a la vista los valores originales.
- **Amplitudes mayores** detectan corrimientos más pequeños, pero reaccionan más lento y difuminan el momento del cambio.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica de promedio móvil con Objetivo 3.000, σ 0.030, amplitud 4 y L 3 da estos promedios y límites y marca el lote 20, en 3.04775 contra el límite superior 3.045.

## Errores comunes

- **Usar los límites de individuos para los promedios móviles.** Los promedios necesitan límites divididos entre √w; con los límites de ±3σ de individuos, la gráfica casi nunca da señal.
- **Olvidar los límites más anchos del inicio.** Los primeros w − 1 puntos promedian menos valores; darles los límites de amplitud completa provoca falsas alarmas.
- **Estimar σ con los promedios móviles.** σ debe salir de los valores individuales, con MR̄/1.128 o con una base estable.
- **Reiniciar los promedios después de cada ajuste sin avisar.** Si reinicias el promedio después de un cambio en el proceso, márcalo en la gráfica para que quien la lea sepa qué puntos comparten datos.

## Preguntas frecuentes

### ¿Cómo elijo la amplitud w?

Las amplitudes mayores detectan corrimientos más pequeños. Como guía aproximada, una amplitud w hace que la gráfica sea tan sensible a un corrimiento de 3σ/√w como una gráfica de individuos lo es a uno de 3σ. Las amplitudes de 3 a 5 son comunes; por encima de unas 8, suele convenir más una gráfica EWMA.

### ¿Qué diferencia hay entre una gráfica de promedio móvil y una EWMA?

El promedio móvil da el mismo peso a los últimos w valores y ninguno a los anteriores. La [gráfica EWMA](learn:ewma-chart) da a cada valor pasado un peso que disminuye poco a poco con la antigüedad. La EWMA responde con más suavidad y suele detectar corrimientos pequeños con menos falsas alarmas.

### ¿Puedo usar una gráfica de promedio móvil para medias de subgrupos?

Sí. Reemplaza σ por el error estándar de las medias de los subgrupos, σ/√n, y promedia las últimas w medias. Lo demás es igual.

### ¿Por qué los primeros límites son más anchos?

Porque los primeros puntos promedian menos de w valores. El promedio de un valor tiene la σ completa; el de dos tiene σ/√2, y así hasta completar la amplitud.
