---
title: Distribución normal: la curva de campana para ingenieros
description: Qué es la distribución normal, la regla 68-95-99.7, los valores z y cómo pasar de una media y una desviación estándar a partes por millón.
slug: distribucion-normal
category: basic-statistics
tools:
related: normality-test, probability-plot, process-capability-explained, sigma-level-ppm-dpmo, super-calculator, histogram
updated: 2026-12-02
---

La **distribución normal** es la curva simétrica en forma de campana que describe cómo se dispersan muchas mediciones alrededor de su promedio. La fijan dos números: la media μ, que define el centro, y la desviación estándar σ, que define el ancho. Cerca del 68% de los valores cae a menos de una desviación estándar de la media, el 95% a menos de dos y el 99.7% a menos de tres. Los ingenieros la usan para convertir una media y una desviación estándar en una predicción: cuántas piezas caerán fuera de un límite, dónde poner un objetivo, qué tan anchos deben ser los límites de control.

## En palabras sencillas

Muchas mediciones, como pesos de llenado o diámetros de flechas, se amontonan en una conocida forma de campana: la mayoría de los valores quedan cerca del promedio, menos quedan más lejos y muy pocos quedan muy lejos, por igual de los dos lados. Esa curva en forma de campana queda fijada por solo dos números, dónde está su centro y qué tan ancha es. Conociéndolos, puedes predecir qué proporción de piezas caerá más allá de un límite, así como conocer la temperatura usual de un pueblo y su vaivén te dice qué tan seguido hiela.

## La forma y sus dos números

Todas las curvas normales tienen la misma forma; solo cambian su centro y su ancho. La altura de la curva en un valor x es:

```formula
f(x) = 1 / (σ√(2π)) · exp(−(x − μ)² / (2σ²))
```

Casi nunca usarás esa fórmula directamente. Lo que importa es el área bajo la curva, porque el área es probabilidad: la parte de la curva abajo de un límite es la proporción de piezas que se espera abajo de ese límite.

Para comparar cualquier valor con cualquier distribución normal, conviértelo en un **valor z**, el número de desviaciones estándar que lo separan de la media:

```formula
z = (x − μ) / σ
```

Un z de 2 significa dos desviaciones estándar arriba de la media, sean cuales sean las unidades. Las áreas para z son las mismas en toda distribución normal, por eso una sola tabla, o una sola función, sirve para todas.

## La regla 68-95-99.7

| Rango | Proporción dentro | Proporción fuera |
| --- | --- | --- |
| μ ± 1σ | 68.27% | 31.73% |
| μ ± 2σ | 95.45% | 4.55% |
| μ ± 3σ | 99.73% | 0.27% (2,700 por millón) |

Las colas son delgadas. Solo 1,350 valores por millón quedan a más de 3σ arriba de la media, y otros tantos abajo. Por eso las gráficas de control ponen sus límites en ±3σ: en un proceso estable y normal, un punto cae fuera por azar solo una vez cada 370 puntos, más o menos. También por eso el área más allá de un límite de especificación, y con ella las partes por millón, cambia tan rápido cuando la media se acerca a ese límite.

Pruébalo: mueve los límites, o la media y la desviación estándar, y mira qué proporción de la curva queda entre los límites.

```demo
{"type": "normal-area", "title": "Área bajo la curva normal estándar", "lower": -1.96, "upper": 1.96, "xLabel": "z"}
```

## Por qué tantas mediciones se ven normales

Cuando un resultado es la suma de muchos efectos pequeños e independientes, sin que ninguno domine, el total tiende a una distribución normal sea cual sea la forma de cada efecto. Un diámetro maquinado es la suma de pequeñas contribuciones del desgaste de la herramienta, la temperatura, el cabeceo del husillo, la dureza del material y el instrumento. Esta tendencia es el teorema del límite central.

También explica por qué los **promedios** se parecen más a una normal que los valores individuales. La media de un subgrupo de n piezas varía con una desviación estándar de σ/√n, y su distribución se acerca más a una campana aunque los valores individuales estén un poco sesgados. Es una de las razones por las que las gráficas Xbarra funcionan bien.

Las sumas de variables normales independientes también son normales, y sus varianzas se suman. Si apilas tres piezas cuyas longitudes varían cada una con σ = 0.02 mm, el ensamble varía con σ = √(3 × 0.02²) = 0.0346 mm, no 0.06 mm.

Pruébalo: aumenta el tamaño de muestra y mira cómo las medias de tiempos de reparación sesgados se acomodan en forma de campana, cada vez más angosta, como σ/√n.

```demo
{"type": "sample-means", "title": "Medias de tiempos de reparación: el teorema del límite central en acción", "mean": 10, "unit": "min", "xLabel": "Tiempo medio de reparación (min)"}
```

## Ejemplo resuelto: frascos abajo del peso de la etiqueta

Una línea de llenado pone mermelada en frascos con un límite inferior de 498 g. El proceso es estable, con una media de μ = 502.0 g y una desviación estándar de σ = 1.5 g.

**¿Cuántos frascos quedan abajo de 498 g?**

```formula
z = (498 − 502.0) / 1.5 = −2.667
P(X < 498) = Φ(−2.667) = 0.00383
```

Φ es el área de la curva normal estándar abajo de z. La respuesta es 0.383%, o 3,830 frascos por millón. En la [supercalculadora](learn:super-calculator), `NORMCDF(498, 502, 1.5)` da 0.00383038056759.

**¿Cuántos pesan más de 505 g?** z = (505 − 502) / 1.5 = 2.0, y el área arriba de 2.0 es 0.02275, así que el 2.3% de los frascos regala más de 3 g.

**¿Qué proporción cae entre 500 y 504 g?** Los dos límites están a 1.333σ de la media: Φ(1.333) − Φ(−1.333) = 0.8176, o 81.8%.

**¿Dónde debe estar la media para que a lo más el 0.1% quede abajo de 498 g?** El z que deja 0.1% en la cola inferior es −3.0902, así que:

```formula
μ = 498 + 3.0902 × 1.5 = 502.64 g
```

`NORMINV(0.999)` da el 3.0902. Subir el objetivo 0.64 g cuesta material en cada frasco.

**¿O qué tan chica debe ser σ para mantener la media en 502.0 g?** σ = (502.0 − 498) / 3.0902 = 1.294 g. Bajar la variación de 1.5 a 1.29 g logra el mismo 0.1% sin regalar producto. Ese balance entre centro y dispersión es el corazón de la [capacidad de proceso](learn:process-capability-explained).

**¿Y los promedios?** El promedio de 5 frascos varía con σ/√5 = 0.671 g. Una auditoría que pesa 5 frascos y revisa el promedio vería un promedio abajo de 500 g solo el 0.14% de las veces, aunque el 9.1% de los frascos individuales está abajo de 500 g. Los promedios esconden las colas, por eso los límites para piezas individuales deben juzgarse con valores individuales.

## Comparar el modelo con datos reales

Los cálculos de arriba valen lo que vale el modelo normal. La planta pesa 50 frascos de la misma línea:

```chart
{"type": "histogram", "title": "Peso de llenado de 50 frascos", "values": [501.9, 502.6, 504.5, 499.4, 504.2, 503.0, 501.9, 500.1, 501.2, 500.5, 500.5, 501.7, 503.2, 499.8, 499.1, 500.6, 500.7, 501.1, 501.7, 503.9, 502.0, 502.1, 502.0, 502.8, 503.7, 503.6, 503.0, 500.2, 503.0, 501.8, 502.5, 504.5, 498.0, 500.8, 502.8, 501.4, 502.0, 501.5, 504.9, 502.3, 501.6, 501.7, 502.9, 504.3, 501.9, 503.9, 502.2, 499.0, 503.8, 498.8], "bins": 8, "lsl": 498, "xLabel": "Peso de llenado (g)"}
```

La media muestral es 501.93 g y la desviación estándar muestral es 1.62 g, cerca de los valores del proceso. 32 de los 50 frascos (64%) quedan a menos de una desviación estándar muestral de la media, contra 68% de una curva normal, y 49 (98%) a menos de dos, contra 95%. Con solo 50 valores, diferencias de ese tamaño son ruido de muestreo normal.

Fíjate en lo que la muestra no puede mostrar: ninguno de los 50 frascos está abajo de 498 g, pero con una tasa de 0.383% esperarías solo 0.19 frascos así en 50. Una muestra pequeña casi no dice nada directo sobre una cola de unos cuantos por mil; el modelo llena ese hueco, así que hay que revisar el modelo. Usa un [histograma](learn:histogram) para la forma general, una [gráfica de probabilidad](learn:probability-plot), donde los datos normales caen en línea recta, y una [prueba de normalidad](learn:normality-test) para una revisión formal.

## Cuando los datos no son normales

Muchas mediciones de ingeniería no son normales, y suponer que lo son puede juzgar muy mal las colas:

- **Características acotadas en cero**, como planitud, cabeceo, redondez, rugosidad o nivel de impurezas, suelen estar sesgadas a la derecha.
- **Los tiempos**, como tiempos de ciclo, de reparación y hasta la falla, son sesgados y muchas veces siguen una distribución lognormal o de Weibull.
- **Los conteos y los datos pasa/no pasa** siguen las distribuciones de Poisson o binomial; ve la [gráfica P](learn:p-chart) y la [gráfica C](learn:c-chart).
- **Las mezclas**, como dos cavidades o dos turnos con medias distintas, pueden verse planas arriba o con dos picos. Sepáralas antes de modelar.
- **Los datos truncados**, después de separar las piezas fuera de los límites, tienen las colas cortadas.

Para datos sesgados, la capacidad se puede juzgar con una distribución ajustada ([capacidad no normal](learn:capability-analysis-nonnormal), [identificación de distribución individual](learn:individual-distribution-identification)) o después de una transformación de [Box-Cox](learn:box-cox-transformation) o de [Johnson](learn:johnson-transformation).

## Malentendidos comunes

- **"Normal" quiere decir usual, no correcto.** Un proceso no normal no está descompuesto; solo necesita otro modelo.
- **La regla práctica no es una prueba.** Que una muestra pequeña siga más o menos el 68-95-99.7 prueba poco sobre las colas lejanas.
- **Los límites de especificación no son 3σ.** El rango ±3σ describe el proceso. Si cabe dentro de la especificación es otra pregunta, que responden [Cp y Cpk](learn:cp-cpk-pp-ppk).
- **Las partes por millón de un estudio corto son estimaciones.** Dependen de la σ usada (dentro o total) y de la forma normal muy lejos en la cola. Ve [nivel sigma, ppm y DPMO](learn:sigma-level-ppm-dpmo).

## Preguntas frecuentes

### ¿Qué es la distribución normal estándar?

La distribución normal con media 0 y desviación estándar 1. Cualquier valor normal se convierte en un valor normal estándar con su valor z, así que las tablas y las funciones solo necesitan la estándar.

### ¿Mis datos tienen que ser normales para una gráfica de control?

No estrictamente. Las gráficas de individuos son las más sensibles a un sesgo fuerte, mientras que las gráficas Xbarra son bastante robustas porque los promedios de subgrupo se parecen más a una normal. Los índices de capacidad y las partes por millón dependen mucho más de la forma, porque describen las colas.

### ¿Por qué 1.96 para 95% de confianza?

Porque el 2.5% de la curva normal estándar queda arriba de z = 1.95996 y el 2.5% abajo de −1.95996, y deja el 95% en medio. `NORMINV(0.975)` en la supercalculadora da 1.95996398454. Ve [intervalos de confianza](learn:confidence-intervals-explained).

### ¿Cómo calculo una probabilidad normal sin tablas?

Usa `NORMCDF(x, media, de)` para la proporción abajo de x y `1 - NORMCDF(x, media, de)` para la proporción arriba, en la [supercalculadora](learn:super-calculator) o en la [calculadora](learn:calculator). `NORMINV(p, media, de)` va al revés, de una proporción a un valor.
