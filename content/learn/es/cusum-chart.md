---
title: Gráfica CUSUM: CUSUM tabular con k y h explicados
description: Cómo la CUSUM tabular acumula las desviaciones arriba y abajo del objetivo, cómo elegir k y h en unidades de σ y un ejemplo de trefilado que detecta un corrimiento de 1σ.
slug: grafica-cusum
category: control-charts
tools: stat.control-charts.time-weighted.cusum
related: ewma-chart, moving-average-chart, individuals-chart, zone-chart, special-cause-tests
updated: 2026-12-02
---

Una **gráfica CUSUM** (suma acumulada) va sumando las desviaciones de cada observación respecto a un objetivo, de modo que un corrimiento pequeño y persistente se convierte en una señal grande. La forma tabular lleva dos sumas: C⁺ junta evidencia de que la media subió y C⁻ de que bajó. Cada suma ignora las desviaciones menores que una holgura K y vuelve a cero cuando la evidencia desaparece. Cuando cualquiera de las dos supera el intervalo de decisión H, la gráfica da una señal.

## En palabras sencillas

Algunos cambios son demasiado pequeños para notarlos lectura por lectura, como un alambre que engrosa unos micrómetros conforme se gasta su dado. Una gráfica CUSUM lleva un total acumulado de qué tan arriba o abajo del objetivo cae cada lectura. Las subidas y bajadas ordinarias se cancelan, pero un cambio pequeño que persiste se sigue sumando hasta que el total cruza una línea y la gráfica avisa. Detecta corrimientos pequeños y constantes mucho antes que una gráfica común.

## Cuándo usarla

- Necesitas detectar corrimientos pequeños de la media, de unas 0.5 a 2 desviaciones estándar, antes que con una gráfica de individuos o una Xbarra.
- Tienes un valor objetivo claro, como una dimensión nominal o un objetivo de llenado.
- Quieres una estimación de cuándo empezó el corrimiento y de qué tamaño es, que la CUSUM tabular da directamente.

Para corrimientos grandes y repentinos, una gráfica de Shewhart como la [gráfica de individuos](learn:individuals-chart) es igual de rápida o más. La [gráfica EWMA](learn:ewma-chart) ofrece una sensibilidad parecida con una presentación que a algunas personas les resulta más fácil de leer.

## Cómo funciona

Fija el objetivo μ₀ y la desviación estándar σ de los valores graficados (valores individuales, o medias de subgrupos con σ/√n). Elige dos constantes en unidades de σ:

- k, la holgura: por lo general la mitad del corrimiento que quieres detectar, así que k = 0.5 para un corrimiento de 1σ. K = kσ.
- h, el intervalo de decisión: comúnmente 4 o 5. H = hσ.

A partir de C⁺₀ = C⁻₀ = 0:

```formula
C⁺ᵢ = máx(0, xᵢ − (μ₀ + K) + C⁺ᵢ₋₁)
C⁻ᵢ = máx(0, (μ₀ − K) − xᵢ + C⁻ᵢ₋₁)
Señal cuando C⁺ᵢ > H o C⁻ᵢ > H
```

Los valores dentro de μ₀ ± K vacían las sumas; los que quedan más allá las alimentan. Cuando C⁺ da señal, la nueva media se puede estimar como μ₀ + K + C⁺ᵢ/N⁺, donde N⁺ es el número de muestras seguidas desde la última vez que C⁺ valió cero. El punto donde empezó la racha de C⁺ distinta de cero es el inicio más probable del corrimiento.

Con k = 0.5, una simulación de 40,000 corridas dio una longitud promedio de corrida en control de unas 167 muestras con h = 4 y unas 467 con h = 5, y de unas 8.4 y 10.3 muestras para detectar un corrimiento de 1σ. El [e-Handbook de NIST/SEMATECH](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc323.htm) explica el mismo método.

Usa solo el intervalo de decisión como señal. Las sumas acumuladas están correlacionadas de un punto a otro, así que las [pruebas de causas especiales](learn:special-cause-tests) basadas en rachas y zonas no aplican.

## Ejemplo

Una línea de trefilado fabrica alambre de cobre con un diámetro objetivo de 2.000 mm. Cada 15 minutos se registra una lectura de un medidor láser. Con un periodo estable, σ = 0.004 mm (4 µm). El equipo usa k = 0.5 y h = 4, así que K = 2 µm y H = 16 µm.

| Muestra | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| x (mm) | 2.005 | 2.003 | 1.993 | 2.003 | 2.002 | 1.995 | 1.999 | 1.998 | 2.008 |
| C⁺ (µm) | 3 | 4 | 0 | 1 | 1 | 0 | 0 | 0 | 6 |
| C⁻ (µm) | 0 | 0 | 5 | 0 | 0 | 3 | 2 | 2 | 0 |

| Muestra | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| x (mm) | 1.996 | 2.001 | 1.998 | 2.004 | 2.008 | 2.002 | 2.003 | 2.008 | 2.008 |
| C⁺ (µm) | 0 | 0 | 0 | 2 | 8 | 8 | 9 | 15 | 21 |
| C⁻ (µm) | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Para la muestra 1, C⁺ = máx(0, 2005 − 2002 + 0) = 3 µm. Para la muestra 3, C⁺ = máx(0, 1993 − 2002 + 4) = 0, mientras que C⁻ = máx(0, 1998 − 1993 + 0) = 5 µm.

```chart
{"type": "control", "title": "CUSUM superior (C+) del diámetro del alambre", "y": [3, 4, 0, 1, 1, 0, 0, 0, 6, 0, 0, 0, 2, 8, 8, 9, 15, 21], "center": 0, "ucl": 16, "limitNames": ["H", "H"], "xLabel": "Muestra", "yLabel": "C+ (µm)"}
```

C⁺ supera H = 16 µm en la muestra 18. C⁻ nunca pasa de 5 µm. C⁺ valió cero por última vez en la muestra 12, así que N⁺ = 6 y la nueva media estimada es 2.000 + 0.002 + 0.021/6 = 2.0055 mm, un corrimiento de unas 1.4σ que empezó alrededor de la muestra 13. En una gráfica de individuos con límites de 1.988 a 2.012 mm, los mismos datos no muestran nada:

```chart
{"type": "control", "title": "Gráfica de individuos del diámetro del alambre", "y": [2.005, 2.003, 1.993, 2.003, 2.002, 1.995, 1.999, 1.998, 2.008, 1.996, 2.001, 1.998, 2.004, 2.008, 2.002, 2.003, 2.008, 2.008], "center": 2.0, "ucl": 2.012, "lcl": 1.988, "xLabel": "Muestra", "yLabel": "Diámetro (mm)"}
```

Se inspeccionó el dado de acabado y mostraba el desgaste temprano que agranda el orificio. Se cambió en el siguiente cambio de carrete, unas dos horas antes del cambio programado.

## Cómo interpretar los resultados

### En palabras sencillas

El total hacia arriba cruzó su línea en la muestra 18. La última vez que partió de cero fue en la muestra 12, así que el corrimiento probablemente empezó cerca de la muestra 13, y el alambre medía entonces unos 2.0055 mm, unos 5.5 micrómetros arriba del objetivo. Una gráfica común de las mismas lecturas no mostró nada. El dado tenía un desgaste incipiente y se cambió unas dos horas antes de su cambio programado.

### Los detalles

- **C⁺ arriba de H** indica que la media subió; **C⁻ arriba de H** indica que bajó.
- **El inicio de la subida** (la última vez que la suma valió cero) marca cuándo empezó más probablemente el corrimiento.
- **La nueva media estimada**, μ₀ + K + C/N, te dice cuánto ajustar.
- **Sumas que suben y vuelven a cero** son normales; la holgura K absorbe el ruido ordinario.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas ponderadas en el tiempo › Gráfica CUSUM con Objetivo 2.000, σ 0.004, k 0.5 y h 4 da C⁺ y C⁻ en las unidades de los datos (0.021 mm en la muestra 18 contra H = 0.016 mm), dibuja C⁻ debajo de cero en una gráfica propia, y nombra la señal en la muestra 18, el inicio de la subida en la muestra 13 y la nueva media 2.0055 mm. Cuando los subgrupos difieren de tamaño, dibuja las sumas en desviaciones estándar contra ±h.

## Errores comunes

- **Usar σ de la desviación estándar total.** Como en cualquier gráfica de control, usa la σ a corto plazo, o las sumas se vacían demasiado rápido y no ven los corrimientos.
- **Elegir k para el corrimiento equivocado.** k = 0.5 está afinada para corrimientos de 1σ. Para corrimientos más grandes, k = 1 reacciona más rápido; para corrimientos diminutos, conviene una k más pequeña.
- **No reiniciar después de una señal.** Después de actuar, reinicia ambas sumas en cero. Algunos las reinician en H/2 (una "respuesta inicial rápida") para detectar una corrección que no funcionó.
- **Leer las sumas como si fueran una gráfica Xbarra.** El nivel de una CUSUM es evidencia acumulada a lo largo de muchos puntos, no el valor actual del proceso.

## Preguntas frecuentes

### ¿Qué significan k y h en una CUSUM?

k es la holgura, en desviaciones estándar: las desviaciones menores que kσ no se suman. h es el intervalo de decisión: la gráfica da señal cuando una suma supera hσ. Una pareja común es k = 0.5 y h = 4 o 5.

### ¿Uso h = 4 o h = 5?

h = 5 da menos falsas alarmas (una longitud de corrida en control cerca de 470 muestras con k = 0.5) pero reacciona un poco más tarde. h = 4 reacciona antes con más falsas alarmas (cerca de 170). Elige según el costo de cada una.

### ¿Qué es una máscara V?

Una forma gráfica antigua de la CUSUM que grafica la suma acumulada simple de las desviaciones y coloca una máscara en forma de V sobre el último punto. Es equivalente a la CUSUM tabular con los ajustes adecuados; la forma tabular es más fácil de calcular y de leer.

### ¿Es mejor una CUSUM que una gráfica EWMA?

Ninguna es mejor en general. Para un tamaño de corrimiento específico, una CUSUM con la k correspondiente es casi óptima. Una [gráfica EWMA](learn:ewma-chart) con λ pequeña se comporta de forma parecida y muestra una media suavizada del proceso que a muchos les resulta más fácil de explicar.
