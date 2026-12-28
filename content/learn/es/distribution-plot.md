---
title: Gráfica de distribución: dibuja una distribución y sus áreas
description: Cómo una gráfica de distribución dibuja una curva de densidad y sombrea las colas, con un ejemplo de peso de llenado y una comparación entre la t y la normal.
slug: grafica-de-distribucion
category: graphs
tools: graph.distribution
related: probability-distributions, normal-distribution-explained, p-value-explained, probability-plot, random-data
updated: 2026-12-02
---

Una **gráfica de distribución** dibuja la curva de una distribución de probabilidad, como la normal, la t, la chi-cuadrada o la F, y puede sombrear el área bajo una parte de ella. El área sombreada es una probabilidad: la proporción de piezas por debajo de un límite, o la probabilidad de que un estadístico de prueba caiga más allá de un valor crítico. A diferencia de casi todas las gráficas, no dibuja tus datos sino un modelo, lo que la vuelve la imagen natural para explicar una probabilidad, un valor crítico o un valor p.

## En palabras sencillas

Una gráfica de distribución dibuja la curva suave que un modelo da para una medición, como la conocida curva de campana, y puede sombrear parte del área debajo de ella. El área sombreada es una probabilidad: la proporción de frascos más ligeros que la etiqueta, por ejemplo. A diferencia de casi todas las gráficas, no grafica tus datos; dibuja el modelo, y por eso es la forma natural de mostrar dónde queda un corte y cuánto cae más allá.

## Cuándo usarla

- Quieres mostrar qué parte de un proceso queda fuera de una especificación, dadas su media y su desviación estándar.
- Explicas un valor crítico o un valor p: la cola sombreada de una distribución t, chi-cuadrada o F.
- Comparas distribuciones, como una t con pocos grados de libertad contra la normal, o un proceso antes y después de un cambio en la media.
- Enseñas o revisas la forma de una distribución antes de usarla en un cálculo.

## Cómo funciona

1. Elige la distribución y sus parámetros: media y desviación estándar para la normal, grados de libertad para la t y la chi-cuadrada, dos grados de libertad para la F, n y p para la binomial, la media para la Poisson.
2. Dibuja su función de densidad de probabilidad (PDF) en el rango donde tiene casi toda su probabilidad. Para una distribución discreta, como la binomial o la Poisson, dibuja barras en cada número entero en lugar de una curva.
3. Para sombrear un área, da una de dos cosas:
   - **un valor x**, y obtén la probabilidad más allá de él con la función de distribución acumulada (CDF): P(X ≤ x) = F(x) para la cola izquierda, 1 − F(x) para la derecha;
   - **una probabilidad**, y obtén el valor x que la delimita con la CDF inversa: x = F⁻¹(p).
4. Sombrea una cola, ambas o el centro, y rotula la probabilidad y el valor de corte.

La altura de una curva de densidad no es una probabilidad; solo las áreas lo son. El área total bajo la curva es 1. Los cálculos detrás de la gráfica son las mismas funciones CDF y CDF inversa que se describen en [distribuciones de probabilidad](learn:probability-distributions).

## Ejemplo

**Peso de llenado.** Una llenadora pone café en frascos con etiqueta de 500 g. El llenado es estable y casi normal, con media de 500.6 g y desviación estándar de 0.4 g. ¿Qué parte de los frascos queda por debajo del peso de la etiqueta?

```chart
{"type": "lines", "title": "Distribución normal del peso de llenado, media 500.6 g, desv. est. 0.4 g", "x": [499, 499.2, 499.4, 499.6, 499.8, 500, 500.2, 500.4, 500.6, 500.8, 501, 501.2, 501.4, 501.6, 501.8, 502, 502.2], "series": [{"name": "Densidad", "y": [0, 0.002, 0.011, 0.044, 0.135, 0.324, 0.605, 0.88, 0.997, 0.88, 0.605, 0.324, 0.135, 0.044, 0.011, 0.002, 0]}], "xLabel": "Peso de llenado (g)", "yLabel": "Densidad"}
```

Una gráfica de distribución sombrea la cola izquierda por debajo de 500 g. Su área es

```formula
P(X < 500) = Φ((500 − 500.6) / 0.4) = Φ(−1.5) = 0.0668
```

así que cerca del 6.7% de los frascos, uno de cada quince, pesa menos de 500 g. En la calculadora de StatLab esto es `NORMCDF(500, 500.6, 0.4)`.

En sentido inverso, la planta quiere como máximo un 1% de frascos por debajo de 500 g. La CDF inversa da el peso por debajo del cual cae el 1% de los frascos con el ajuste actual: `NORMINV(0.01, 500.6, 0.4)` = 499.67 g. Para subir ese punto del 1% a 500 g con la misma dispersión, la media tiene que subir a 500 + 2.326 × 0.4 = 500.93 g, donde 2.326 es `NORMINV(0.99)`. La gráfica hace visible el compromiso: mover la curva 0.33 g a la derecha reduce la cola sombreada del 6.7% al 1%.

**La distribución t contra la normal.** Otro uso común es comparar formas. La distribución t con 4 grados de libertad, la que corresponde a una muestra de 5, tiene el mismo centro que la normal estándar pero colas más pesadas:

```chart
{"type": "lines", "title": "Normal estándar y distribución t con 4 grados de libertad", "x": [-4, -3.5, -3, -2.5, -2, -1.5, -1, -0.5, 0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4], "series": [{"name": "Normal", "y": [0.0001, 0.0009, 0.0044, 0.0175, 0.054, 0.1295, 0.242, 0.3521, 0.3989, 0.3521, 0.242, 0.1295, 0.054, 0.0175, 0.0044, 0.0009, 0.0001]}, {"name": "t, 4 gl", "y": [0.0067, 0.0113, 0.0197, 0.0357, 0.0663, 0.1229, 0.2147, 0.3223, 0.375, 0.3223, 0.2147, 0.1229, 0.0663, 0.0357, 0.0197, 0.0113, 0.0067]}], "xLabel": "Valor", "yLabel": "Densidad"}
```

Sombrear ambas colas más allá de ±2 da 0.0455 bajo la normal, pero 0.116 bajo la t con 4 grados de libertad. Los valores de corte para el 2.5% en cada cola son 1.960 para la normal y 2.776 para la t con 4 gl (`TINV(0.975, 4)`). Por eso los intervalos de confianza de muestras pequeñas son más anchos: la curva t pone más probabilidad lejos del centro.

## Cómo interpretar los resultados

### En palabras sencillas

Con frascos que promedian 500.6 g y una distancia típica de 0.4 g a ese promedio, la cola sombreada debajo de 500 g contiene el 6.7% de los frascos, uno de cada quince bajo la etiqueta. Para dejar solo el 1% de los frascos bajo 500 g sin reducir la dispersión, el promedio tiene que subir a unos 500.93 g; la gráfica muestra la curva corriéndose a la derecha y la cola encogiéndose. La segunda gráfica muestra por qué las muestras pequeñas dan rangos más anchos: la curva que se usa para una muestra de 5 es más baja en el centro y más gruesa en las colas, así que el 11.6% de su área queda a más de 2 unidades del centro, contra el 4.6% bajo la curva de campana.

### Los detalles

- **Área sombreada = probabilidad.** Léela en el rótulo, no a ojo; las colas se ven delgadas aunque contengan varios por ciento.
- **Los valores de corte** son donde empieza el sombreado. Un corte unilateral del 5% queda más cerca del centro que uno bilateral del 5%, que pone 2.5% en cada cola.
- **Compara curvas** por centro, dispersión y colas. Una curva más baja en el centro y más alta en las colas, como la t frente a la normal, da valores más extremos.
- **Revisa los parámetros en el título.** Una gráfica vale lo que valen la media, la desviación estándar o los grados de libertad que la generan.

## Errores comunes

- **Leer la altura de la curva como probabilidad.** En una distribución continua, la probabilidad de un valor exacto es cero; solo cuentan las áreas.
- **Suponer que el modelo describe el proceso.** Una curva normal con la media y la desviación estándar correctas igual subestima o sobreestima las colas si los datos están sesgados. Revisa primero con una [gráfica de probabilidad](learn:probability-plot).
- **Confundir áreas de una y dos colas.** Indica qué cola, o ambas, está sombreada.
- **Usar estadísticas muestrales como si fueran exactas.** La media y la desviación estándar de 20 piezas son estimaciones; la cola sombreada hereda su incertidumbre.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica de distribución y un histograma?

Un [histograma](learn:histogram) muestra tus datos. Una gráfica de distribución muestra una distribución teórica con los parámetros que eliges. Puedes compararlas superponiendo una curva ajustada sobre un histograma.

### ¿Cómo encuentro el área bajo una curva normal?

Usa la función de distribución acumulada: `NORMCDF(x, media, de)` da el área a la izquierda de x, y `1 - NORMCDF(x, media, de)` el área a la derecha. Consulta [distribuciones de probabilidad](learn:probability-distributions) para las demás distribuciones.

### ¿Qué es un valor crítico en una gráfica de distribución?

El valor x que delimita un área de cola elegida, como el 2.5% en cada cola para una prueba bilateral al 5%. Sale de la CDF inversa, por ejemplo `TINV(0.975, gl)`.

### ¿Una gráfica de distribución puede mostrar distribuciones discretas?

Sí. Para la binomial o la Poisson dibuja barras en los números enteros, y la altura de cada barra es una probabilidad.
