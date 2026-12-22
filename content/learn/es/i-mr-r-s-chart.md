---
title: Gráfica I-MR-R/S (entre/dentro): gráfica de control de tres vías
description: Cuando las medias de los subgrupos varían más de lo que predice la dispersión interna, la gráfica I-MR-R/S da límites realistas. Fórmulas y un ejemplo.
slug: grafica-i-mr-r-s
category: control-charts
tools: stat.control-charts.subgroups.i-mr-r-s
related: xbar-r-chart, i-mr-chart, capability-between-within, multi-vari-chart, common-vs-special-cause-variation
updated: 2026-12-02
---

Una **gráfica I-MR-R/S**, también llamada gráfica entre/dentro o de tres vías, vigila un proceso en el que cada subgrupo es un conjunto de lecturas que comparten una fuente de variación. Muestra tres cosas: las medias de los subgrupos en una gráfica de individuos (I), los rangos móviles de esas medias en una gráfica MR y la dispersión dentro de cada subgrupo en una gráfica R o S. Su propósito es dar límites realistas cuando las medias de los subgrupos varían más de lo que predice la dispersión dentro de los subgrupos.

## En palabras sencillas

A veces cada grupo de lecturas comparte una fuente de variación, como cinco lecturas de espesor a lo ancho de un rollo de película. Entonces los rollos difieren entre sí más que las lecturas dentro de un rollo, y una gráfica común de promedios da falsas alarmas todo el tiempo. Esta gráfica de tres partes lo corrige: grafica los promedios de los rollos con líneas basadas en cuánto varían de verdad los rollos, los saltos de un rollo a otro y la dispersión dentro de cada rollo, para que cada tipo de variación se juzgue en sus propios términos.

## Cuándo usarla

- Cada subgrupo viene de una unidad de algo más grande: varias lecturas de espesor a lo ancho de un rollo, varios sitios de una oblea, varias botellas de un ciclo de un cabezal de llenado, varias mediciones de un lote.
- En una [gráfica Xbarra-R](learn:xbar-r-chart), muchas medias de subgrupo caen fuera de los límites, pero nada en el proceso parece haber cambiado. Eso suele indicar una fuente de variación real y permanente entre subgrupos que el rango dentro del subgrupo no capta.
- Quieres ver por separado la variación dentro de cada unidad y entre unidades, como en un [análisis de capacidad entre/dentro](learn:capability-between-within).

Si los subgrupos son de verdad racionales, sin variación sistemática entre ellos, la herramienta correcta es una [gráfica Xbarra-R](learn:xbar-r-chart) normal. Si solo tienes un valor por unidad, usa la [gráfica I-MR](learn:i-mr-chart).

## Cómo funciona

Para m subgrupos de n lecturas, calcula la media x̄ᵢ y el rango Rᵢ de cada subgrupo (o la desviación estándar sᵢ si n ≥ 10).

1. **Gráfica I de las medias.** Trata las medias como valores individuales. Sus rangos móviles MRᵢ = |x̄ᵢ − x̄ᵢ₋₁| dan σ̂ para las medias:

```formula
σ̂_x̄ = MR̄ / 1.128
LCS = x̄̄ + 3σ̂_x̄    LC = x̄̄    LCI = x̄̄ − 3σ̂_x̄
```

2. **Gráfica MR de las medias.** LCS = 3.267 MR̄, LCI = 0.
3. **Gráfica R dentro de los subgrupos.** LCS = D₄R̄, LCI = D₃R̄, como en una [gráfica R](learn:r-chart) normal (o B₃s̄ y B₄s̄ en una [gráfica S](learn:s-chart)).

La diferencia clave con la gráfica Xbarra-R es el paso 1: los límites de las medias salen de cuánto se mueven de verdad las medias de un subgrupo al siguiente, no de R̄. La variación se divide en partes:

```formula
σ̂_dentro = R̄ / d₂
σ̂_entre = √( σ̂_x̄² − σ̂_dentro² / n )
σ̂_total = √( σ̂_entre² + σ̂_dentro² )
```

Aplica las ocho [pruebas de causas especiales](learn:special-cause-tests) a la gráfica I, las pruebas 1 a 4 a la gráfica R y solo la prueba 1 a la gráfica MR, cuyos puntos están correlacionados.

## Ejemplo

Una línea de película soplada fabrica película para empaque de 50 µm. Al terminar cada rollo, un técnico mide el espesor en 5 posiciones a lo ancho. Los dos primeros rollos:

| Rollo | Espesor (µm) | x̄ | R |
| --- | --- | --- | --- |
| 1 | 48.6, 48.5, 49.6, 49.1, 50.7 | 49.30 | 2.2 |
| 2 | 48.0, 49.8, 48.9, 50.6, 47.7 | 49.00 | 2.9 |

Después de 20 rollos: x̄̄ = 49.933 µm, R̄ = 2.25 µm, y el rango móvil promedio de las medias de los rollos MR̄ = 1.871 µm.

Una gráfica Xbarra-R pondría los límites en 49.933 ± 0.577 × 2.25, es decir, de 48.63 a 51.23 µm, y 7 de las 20 medias quedarían fuera. La gráfica de tres vías usa en cambio σ̂_x̄ = 1.871 / 1.128 = 1.658 µm:

- Gráfica I: LCS = 49.933 + 3 × 1.658 = 54.91 µm; LCI = 44.96 µm.
- Gráfica MR: LCS = 3.267 × 1.871 = 6.11 µm.
- Gráfica R: LCS = 2.114 × 2.25 = 4.76 µm; LCI = 0.

```chart
{"type": "control", "title": "Gráfica I del espesor medio por rollo", "y": [49.3, 49.0, 51.92, 50.8, 47.92, 50.14, 49.04, 50.3, 48.6, 49.98, 50.72, 51.18, 50.6, 50.06, 47.92, 53.1, 48.12, 51.46, 49.74, 48.76], "center": 49.93, "ucl": 54.91, "lcl": 44.96, "xLabel": "Rollo", "yLabel": "Espesor medio (µm)"}
```

```chart
{"type": "control", "title": "Gráfica MR de las medias por rollo", "y": [0.3, 2.92, 1.12, 2.88, 2.22, 1.1, 1.26, 1.7, 1.38, 0.74, 0.46, 0.58, 0.54, 2.14, 5.18, 4.98, 3.34, 1.72, 0.98], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20"], "center": 1.871, "ucl": 6.11, "lcl": 0, "xLabel": "Rollo", "yLabel": "Rango móvil (µm)"}
```

```chart
{"type": "control", "title": "Gráfica R dentro de cada rollo", "y": [2.2, 2.9, 2.5, 2.0, 1.7, 2.7, 1.4, 2.6, 1.0, 2.5, 3.2, 3.0, 3.5, 2.5, 2.5, 1.1, 1.2, 2.8, 0.8, 2.9], "center": 2.25, "ucl": 4.76, "lcl": 0, "xLabel": "Rollo", "yLabel": "Rango (µm)"}
```

Las tres gráficas están en control. La variación de rollo a rollo es constante y predecible; simplemente es mayor que la variación a lo ancho de un rollo. Al dividirla: σ̂_dentro = 2.25 / 2.326 = 0.967 µm, σ̂_entre = √(1.658² − 0.967²/5) = 1.600 µm y σ̂_total = 1.870 µm. La mayor palanca para una película más pareja es el componente entre rollos, lo que apunta a cambios lentos en la temperatura de la masa fundida o en la velocidad de jalado más que a la abertura del dado.

## Cómo interpretar los resultados

### En palabras sencillas

Las tres gráficas muestran solo variación ordinaria. Una gráfica común de promedios habría marcado 7 de los 20 rollos, todas falsas alarmas, porque juzga a los rollos por la dispersión mucho menor dentro de un rollo. La variación de un rollo a otro es estable y predecible; simplemente es mayor que la variación a lo ancho de un rollo. Eso dirige el trabajo de mejora a lo que cambia despacio de rollo a rollo, como la temperatura de la masa fundida o la velocidad de jalado, más que a la abertura del dado, que fija la dispersión a lo ancho.

### Los detalles

- **Gráfica I:** un punto fuera de los límites indica que el promedio de un rollo fue inusual aun tomando en cuenta la variación normal entre rollos.
- **Gráfica MR:** un rango móvil grande señala un salto repentino entre dos subgrupos consecutivos.
- **Gráfica R o S:** un punto alto indica que un rollo quedó inusualmente disparejo a lo ancho, por ejemplo por un depósito en el labio del dado.
- **Compara σ̂_entre con σ̂_dentro.** El que sea mayor es donde el trabajo de mejora rinde primero.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas de variables para subgrupos › Gráfica I-MR-R/S (entre/dentro), con los 20 rollos por Rbarra, da x̄̄ 49.933, MR̄ 1.871, σ̂ de las medias 1.658, σ̂_dentro 0.967, σ̂_entre 1.600 y σ̂_total 1.870; los límites de la gráfica I de 44.96 a 54.91, el límite superior de la gráfica MR 6.11, y la gráfica R alrededor de R̄ 2.25 hasta 4.76, sin ningún punto fuera.

## Errores comunes

- **Usar la gráfica de tres vías para esconder causas especiales.** Los límites más anchos solo se justifican cuando la variación entre subgrupos es una parte estable y rutinaria del proceso. Si viene de algo que puedes corregir, corrígelo.
- **Mezclar posiciones con tiempo dentro del subgrupo.** Las lecturas de un subgrupo deben pertenecer a la misma unidad o momento; lecturas de rollos distintos en un subgrupo vuelven inútil la gráfica R.
- **Buscar rachas en la gráfica MR.** Los rangos móviles consecutivos comparten un valor, así que solo cuentan los puntos arriba del LCS.
- **Olvidar que la gráfica I muestra medias.** Las lecturas individuales se dispersan más que los límites de la gráfica I.

## Preguntas frecuentes

### ¿Por qué hay tantos puntos fuera en mi gráfica Xbarra-R?

Los límites de Xbarra salen del rango dentro de los subgrupos. Si hay una fuente constante de variación entre subgrupos (rollos, lotes, cavidades), el rango nunca la ve, así que los límites quedan demasiado angostos. La gráfica I-MR-R/S dimensiona los límites con la variación real de las medias.

### ¿Cuándo uso R y cuándo S para la parte interna?

Usa el rango para subgrupos de hasta unas 9 lecturas y la desviación estándar para 10 o más, la misma regla que en la [gráfica Xbarra-S](learn:xbar-s-chart).

### ¿Qué pasa si σ̂_x̄² es menor que σ̂_dentro²/n?

Entonces la estimación de la variación entre subgrupos es cero: las medias no varían más de lo que predice la dispersión dentro de los subgrupos, y lo adecuado es una gráfica Xbarra-R normal.

### ¿Esta gráfica se relaciona con la gráfica multi-vari?

Las dos miran la variación dentro de las unidades y entre ellas. La [gráfica multi-vari](learn:multi-vari-chart) es una herramienta gráfica para encontrar qué familia de variación domina; la gráfica de tres vías pone límites a cada familia para vigilarla de forma continua.
