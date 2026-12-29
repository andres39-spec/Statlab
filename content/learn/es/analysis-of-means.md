---
title: Análisis de medias (ANOM): límites de decisión explicados
description: Cómo el análisis de medias compara la media de cada grupo con la media general en una gráfica con límites de decisión y en qué se distingue del ANOVA.
slug: analisis-de-medias
category: anova
tools: stat.anova.means
related: one-way-anova, xbar-r-chart, control-charts-explained, test-for-equal-variances, p-chart
updated: 2026-12-14
---

El **análisis de medias (ANOM)** compara la media de cada grupo con la media general y grafica el resultado como una gráfica de control: una línea central en la media general y dos límites de decisión. Un grupo cuya media cae fuera de los límites difiere significativamente del promedio de todos los grupos. Responde la misma pregunta general que el [ANOVA de un factor](learn:one-way-anova), si los grupos difieren, pero además muestra de un vistazo qué grupos son los responsables y en qué dirección.

## En palabras sencillas

Imagina un molde con seis cavidades que hacen la misma pieza, y quieres saber si alguna hace piezas más pesadas o más ligeras que las demás. El análisis de medias compara el promedio de cada grupo con el promedio de todos los grupos y dibuja dos líneas alrededor, como barandales. Un grupo cuyo promedio cae fuera de los barandales sí es distinto del resto, por más de lo que el azar explicaría; un grupo dentro de los barandales no se puede distinguir del resto con los datos que tienes. Ves de inmediato qué grupos sobresalen y hacia qué lado.

## Cuándo usarlo

- Comparas varias máquinas, cavidades, operadores, proveedores o lotes y quieres saber cuáles se apartan del resto.
- Necesitas un resultado que la gente de piso pueda leer sin formación estadística: "la cavidad 3 sale pesada, la cavidad 5 sale ligera".
- Quieres una prueba formal con una tasa conocida de falsas alarmas, no solo una [gráfica de control](learn:control-charts-explained) de las medias de los grupos.
- Tus datos son mediciones (ANOM normal), proporciones defectuosas (ANOM binomial) o conteos de defectos (ANOM de Poisson); la idea es la misma.

El método viene de Ellis Ott, que lo diseñó para ingenieros en los años sesenta.

## Cómo funciona

Para k grupos del mismo tamaño n, con medias de grupo ȳᵢ, media general ȳ̄ y desviación estándar combinada S (la raíz cuadrada del cuadrado medio del error del ANOVA, con ν = k(n − 1) grados de libertad), los límites de decisión son:

```formula
LSD, LID = ȳ̄ ± h(α; k, ν) · S · √((k − 1) / (k·n))
```

El factor √((k − 1)/(kn)) es el error estándar de la diferencia entre la media de un grupo y la media general, que incluye a ese grupo. El valor crítico h es mayor que un valor t porque cubre las k comparaciones a la vez, de modo que la probabilidad de que algún grupo quede fuera solo por azar es α. Las k desviaciones respecto a la media general están correlacionadas (la correlación es −1/(k − 1) con tamaños iguales), así que h sale de la distribución t multivariada. Existen tablas de h; **Estadísticas › ANOVA › Análisis de medias** de StatLab lo calcula para cualquier α, k y ν, y da los números de abajo.

Comparado con el ANOVA de un factor:

- El ANOVA pregunta "¿hay alguna diferencia entre las medias?" y da un solo valor p.
- El ANOM pregunta "¿qué medias difieren de la media general?" y pone todos los grupos en una sola imagen.
- Los dos suelen coincidir. El ANOM es más sensible cuando uno o dos grupos se apartan de un conjunto de grupos parecidos; el ANOVA es más sensible cuando las medias están repartidas de manera pareja.

El ANOM supone, igual que el ANOVA, datos más o menos normales dentro de los grupos y varianzas iguales. Para revisar las varianzas, usa una [prueba de varianzas iguales](learn:test-for-equal-variances) (también existe un ANOM para varianzas).

## Ejemplo

Un molde de inyección de seis cavidades fabrica una tapa de polipropileno con un peso nominal de 12.40 g. El ingeniero de proceso pesa cinco tapas de cada cavidad, tomadas de los mismos disparos:

| Cavidad | Pesos (g) | Media |
| --- | --- | --- |
| 1 | 12.41, 12.37, 12.38, 12.25, 12.51 | 12.384 |
| 2 | 12.49, 12.40, 12.47, 12.44, 12.39 | 12.438 |
| 3 | 12.58, 12.50, 12.50, 12.47, 12.55 | 12.520 |
| 4 | 12.37, 12.41, 12.34, 12.39, 12.33 | 12.368 |
| 5 | 12.35, 12.31, 12.32, 12.32, 12.24 | 12.308 |
| 6 | 12.46, 12.53, 12.31, 12.31, 12.32 | 12.386 |

Media general ȳ̄ = 12.4007 g. S combinada = 0.0656 g con ν = 6 × 4 = 24 grados de libertad. Para α = 0.05, k = 6 y ν = 24, h = 2.834, así que:

```formula
Mitad del ancho = 2.834 × 0.0656 × √(5/30) = 0.0759 g
LSD = 12.4766 g    LID = 12.3248 g
```

```chart
{"type": "control", "title": "Análisis de medias del peso de la tapa por cavidad, α = 0.05", "y": [12.384, 12.438, 12.52, 12.368, 12.308, 12.386], "center": 12.4007, "ucl": 12.4766, "lcl": 12.3248, "x": ["1", "2", "3", "4", "5", "6"], "limitNames": ["LSD", "LID"], "xLabel": "Cavidad", "yLabel": "Peso medio (g)"}
```

La cavidad 3 (12.520 g) queda arriba del límite superior de decisión y la cavidad 5 (12.308 g) abajo del inferior. Las otras cuatro quedan dentro. Para comparar, un ANOVA de un factor con los mismos datos da F = 5.99 con 5 y 24 grados de libertad, p = 0.001: coincide en que las cavidades difieren, pero no dice cuáles.

## Cómo interpretar los resultados

### En palabras sencillas

La cavidad 3 hace las tapas pesadas, con un promedio de 12.520 gramos, arriba del barandal superior en 12.4766, y la cavidad 5 las hace ligeras, con 12.308, abajo del barandal inferior en 12.3248. Las otras cuatro cavidades quedan entre los barandales, así que cinco piezas de cada una no alcanzan para distinguirlas de la cavidad promedio. Busca qué tienen de distinto las cavidades 3 y 5, como la forma en que entra el plástico o cómo se enfrían. Estar dentro de los barandales no quiere decir que las piezas cumplan la especificación de peso; eso se revisa aparte.

### Los detalles

- **Los puntos fuera de los límites son los hallazgos.** La cavidad 3 llena pesado y la 5 llena ligero, en relación con la cavidad promedio. Las causas típicas son coladas desbalanceadas, una entrada parcialmente tapada o una diferencia de enfriamiento.
- **Los puntos dentro de los límites no quedan demostrados iguales.** Las cavidades 1, 2, 4 y 6 no se distinguen del promedio con cinco piezas cada una.
- **Si cambias α, los límites se mueven.** Con α = 0.01, h = 3.521 y los límites son 12.3064 y 12.4950 g. La cavidad 3 sigue fuera; la cavidad 5, con 12.308, queda apenas dentro. Elige α antes de ver los datos.
- **Compara contra la especificación por separado.** El ANOM te dice si las cavidades difieren entre sí, no si cumplen la tolerancia de peso.
- **Mira también la dispersión.** Las cavidades 1 y 6 tienen los rangos más grandes; una cavidad puede tener una media normal y aun así producir piezas malas.

## Errores comunes

- **Usar límites de control (±3σ) en lugar de límites de decisión.** Los límites de control ignoran cuántos grupos comparas y la incertidumbre de S. Los límites de decisión fijan la tasa total de falsas alarmas en α.
- **Tratar el ANOM como monitoreo del proceso.** El ANOM compara grupos en un estudio. Una gráfica de control vigila un proceso en el tiempo.
- **Mezclar efectos del tiempo con efectos de grupo.** Toma las muestras de los mismos disparos, como aquí, para que una deriva en el tiempo no parezca una diferencia entre cavidades.
- **Ignorar varianzas desiguales.** Si un grupo es mucho más variable, la S combinada no representa bien a ninguno.
- **Usarlo con tamaños de grupo muy distintos sin ajustar.** Entonces los límites cambian por grupo; una buena herramienta calcula un par para cada uno.

## Preguntas frecuentes

### ¿Qué diferencia hay entre ANOM y ANOVA?

El ANOVA prueba si alguna media difiere y da un solo valor p. El ANOM prueba cada media contra la media general y muestra el resultado como gráfica, así que ves qué grupos difieren y en qué dirección.

### ¿De dónde sale el valor h?

De la distribución t multivariada de las desviaciones de los grupos, que depende de α, del número de grupos y de los grados de libertad del error. Hay tablas publicadas; el software lo calcula numéricamente.

### ¿Puedo usar el ANOM con proporciones defectuosas?

Sí. El ANOM binomial usa la proporción general como línea central y su error estándar para los límites, de forma parecida a una [gráfica P](learn:p-chart) con límites de decisión en lugar de límites de control. Necesita suficientes defectuosos por grupo para que valga la aproximación normal.

### ¿El ANOM es lo mismo que una gráfica Xbarra?

Se parecen, pero una [gráfica Xbarra](learn:xbar-r-chart) usa ±3 errores estándar y vigila un proceso en el tiempo. El ANOM usa h, elegido para que todo el conjunto de comparaciones tenga una tasa de falsas alarmas de α.
