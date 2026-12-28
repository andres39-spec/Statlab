---
title: Gráfica de rango móvil: vigila la variación a corto plazo
description: Qué muestra una gráfica de rango móvil (MR), por qué su límite superior es 3.267 MR̄, qué pruebas aplican y un ejemplo de moldeo donde la variación salta.
slug: grafica-de-rango-movil
category: control-charts
tools: stat.control-charts.individuals.mr
related: i-mr-chart, individuals-chart, r-chart, special-cause-tests, chunky-data-check
updated: 2026-12-02
---

Una **gráfica de rango móvil**, o gráfica MR, muestra la diferencia absoluta entre cada valor y el anterior. Vigila la variación a corto plazo, de punto a punto, de un proceso que se mide un valor a la vez. Es la mitad inferior de la [gráfica I-MR](learn:i-mr-chart): cumple el mismo papel que la [gráfica R](learn:r-chart) para subgrupos, con cada "subgrupo" formado por dos valores consecutivos.

## En palabras sencillas

Una gráfica de rangos móviles muestra cuánto saltó cada valor respecto al anterior. Vigila la estabilidad de corto plazo, de un valor al siguiente, de un proceso que se mide un valor a la vez. Los saltos ordinarios quedan debajo de una línea; un salto arriba de ella significa que algo cambió de repente entre dos lecturas, y vale la pena revisarlo aunque cada valor se vea bien por sí mismo.

## Cuándo usarla

- Graficas valores individuales y quieres saber si el proceso se volvió más errático, aunque el promedio no se haya movido.
- Estás fijando los límites de una [gráfica de individuos](learn:individuals-chart) y necesitas comprobar que MR̄, que define esos límites, no esté inflado por unos cuantos saltos inusuales.
- Sospechas problemas intermitentes: una válvula que se pega de vez en cuando, un alimentador que se salta, un sensor con una conexión floja.

## Cómo funciona

Para los valores x₁ a xₙ en orden de tiempo:

```formula
MRᵢ = |xᵢ − xᵢ₋₁|,   i = 2 … n
MR̄ = (MR₂ + … + MRₙ) / (n − 1)
```

El rango móvil es el rango de un subgrupo de dos, así que aplican las constantes de la gráfica R para n = 2: d₂ = 1.128, D₃ = 0, D₄ = 3.267.

```formula
LCS = 3.267 MR̄    LC = MR̄    LCI = 0
σ̂ = MR̄ / 1.128
```

El primer punto no tiene rango móvil, así que la gráfica MR tiene un punto menos que los datos.

Usa solo la prueba 1 (un punto arriba del LCS). Cada rango móvil comparte un valor con sus vecinos, así que los puntos consecutivos están correlacionados; las pruebas de rachas como "9 seguidos arriba de la línea central" se activarían mucho más seguido que su tasa nominal. La distribución de los rangos móviles también es muy asimétrica, lo que descarta las pruebas de zonas.

## Ejemplo

Una celda de moldeo por inyección fabrica una carcasa de nylon. Cada 10 minutos el operador pesa un disparo (pieza más colada). Las primeras 20 muestras forman la base, y siguen 10 más (gramos):

| Muestras 1–6 | 7–12 | 13–18 | 19–24 | 25–30 |
| --- | --- | --- | --- | --- |
| 41.83, 41.95, 41.92, 42.08, 42.03, 41.84 | 42.03, 41.96, 42.03, 42.20, 42.03, 41.85 | 41.93, 42.12, 42.08, 41.83, 42.09, 41.92 | 41.88, 42.12, 42.14, 41.86, 41.89, 41.97 | 42.26, 41.75, 42.27, 42.24, 42.25, 42.13 |

Los 19 rangos móviles de la base suman 2.67 g, así que MR̄ = 0.1405 g.

- Gráfica MR: LCS = 3.267 × 0.1405 = 0.459 g; LCI = 0.
- σ̂ = 0.1405 / 1.128 = 0.1246 g, lo que da límites de individuos de 41.986 ± 0.374, de 41.612 a 42.360 g.

```chart
{"type": "control", "title": "Gráfica de rango móvil del peso del disparo", "y": [0.12, 0.03, 0.16, 0.05, 0.19, 0.19, 0.07, 0.07, 0.17, 0.17, 0.18, 0.08, 0.19, 0.04, 0.25, 0.26, 0.17, 0.04, 0.24, 0.02, 0.28, 0.03, 0.08, 0.29, 0.51, 0.52, 0.03, 0.01, 0.12], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30"], "center": 0.141, "ucl": 0.459, "lcl": 0, "xLabel": "Muestra", "yLabel": "Rango móvil (g)"}
```

```chart
{"type": "control", "title": "Gráfica de individuos del peso del disparo", "y": [41.83, 41.95, 41.92, 42.08, 42.03, 41.84, 42.03, 41.96, 42.03, 42.2, 42.03, 41.85, 41.93, 42.12, 42.08, 41.83, 42.09, 41.92, 41.88, 42.12, 42.14, 41.86, 41.89, 41.97, 42.26, 41.75, 42.27, 42.24, 42.25, 42.13], "center": 41.986, "ucl": 42.36, "lcl": 41.612, "xLabel": "Muestra", "yLabel": "Peso del disparo (g)"}
```

Todos los pesos quedan dentro de los límites de individuos, pero los rangos móviles que llegan a las muestras 26 (0.51 g) y 27 (0.52 g) superan el límite de la gráfica MR: el peso bajó medio gramo y regresó de inmediato. La bitácora del secador muestra una falla de la resistencia alrededor de la muestra 24. El nylon húmedo cambia su viscosidad de un disparo a otro, así que el colchón y el peso del disparo se volvieron erráticos. Se reparó el secador y se purgó el material húmedo.

## Cómo interpretar los resultados

### En palabras sencillas

Cada peso de inyección se mantuvo dentro de su rango ordinario, pero los saltos hacia las muestras 26 y 27, de cerca de medio gramo cada uno, quedaron arriba de la línea: el peso bajó medio gramo y regresó de inmediato. La bitácora del secador mostró una falla del calentador cerca de la muestra 24; el nylon húmedo fluye distinto de una inyección a otra, así que el peso se volvió errático. Se reparó el secador y se purgó el material húmedo. Cuando la gráfica de saltos da una señal, mira los valores a su alrededor: dos saltos altos seguidos significan un valor raro, y un solo salto alto significa que el nivel se movió.

### Los detalles

- **Un punto arriba del LCS** marca un salto entre dos valores consecutivos. Un valor raro produce dos rangos móviles altos seguidos (el de entrada y el de salida); un cambio de nivel produce solo uno.
- **Mira los valores individuales alrededor de la señal** para distinguir un pico aislado de un cambio de nivel.
- **Muchos rangos móviles exactamente en cero** sugieren que la resolución de la medición es demasiado gruesa para el proceso; consulta la [revisión de resolución de datos](learn:chunky-data-check).
- **Una gráfica MR en control** es lo que vuelve confiables los límites de individuos, porque esos límites salen de MR̄.

## Errores comunes

- **Buscar rachas en la gráfica MR.** Los rangos móviles consecutivos se traslapan, así que las rachas arriba o abajo de la línea central no significan lo mismo que en una gráfica I.
- **Dejar rangos móviles grandes en la base.** Unos cuantos saltos grandes por causas especiales conocidas inflan MR̄ y ensanchan ambas gráficas. Quítalos cuando encuentres sus causas y recalcula.
- **Graficar los datos fuera de orden.** Si los valores se ordenan o se reagrupan, los rangos móviles no miden nada útil.
- **Usar rangos móviles con datos autocorrelacionados.** Cuando cada valor sigue de cerca al anterior (lecturas cada segundo de un proceso lento), MR̄ queda demasiado pequeño y las dos gráficas dan falsas alarmas.

## Preguntas frecuentes

### ¿Por qué la gráfica de rango móvil no tiene límite inferior?

Para el rango de dos valores, la fórmula MR̄ − 3σ_MR da un número negativo, así que el límite inferior se fija en cero. Un rango móvil no puede ser negativo.

### ¿Puedo usar un rango móvil de más de dos valores?

Sí, con las constantes correspondientes (por ejemplo d₂ = 1.693 y D₄ = 2.574 para tramos de 3). Los tramos de 2 son el estándar porque reaccionan más rápido y se interpretan con más sencillez.

### ¿Debo mostrar la gráfica MR en los reportes?

Para la revisión diaria, muchos muestran solo la [gráfica de individuos](learn:individuals-chart). Guarda la gráfica MR para fijar y revisar los límites, y mírala cada vez que la gráfica I dé una señal.
