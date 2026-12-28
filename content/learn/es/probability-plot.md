---
title: Gráfica de probabilidad normal: cómo hacerla e interpretarla
description: Cómo una gráfica de probabilidad compara los datos con una distribución mediante posiciones de graficación y una recta, con 12 pruebas de tensión de ejemplo.
slug: grafica-de-probabilidad
category: graphs
tools: graph.probability
related: normality-test, histogram, normal-distribution-explained, individual-distribution-identification, capability-analysis-normal, reliability-distribution-analysis
updated: 2026-12-02
---

Una **gráfica de probabilidad** revisa si los datos siguen una distribución en particular, casi siempre la normal. Dibuja cada valor ordenado contra el percentil que tendría si los datos vinieran de esa distribución, en ejes escalados de modo que los datos de esa distribución caigan sobre una recta. Puntos cerca de la recta apoyan la distribución; las curvas sistemáticas muestran cómo se apartan de ella. A diferencia de un histograma, funciona bien con apenas 10 o 15 valores y muestra con claridad las colas, que es donde se hacen las estimaciones de capacidad y confiabilidad.

## En palabras sencillas

Muchos cálculos suponen que los datos siguen una forma particular, casi siempre la curva en forma de campana donde la mayoría de los valores quedan cerca del centro. Una gráfica de probabilidad lo revisa alineando tus valores ordenados contra donde esa forma dice que deberían caer, en una escala que convierte la forma en una línea recta. Si los puntos se pegan a la línea, la forma se ajusta; una curva muestra en qué difieren los datos. Funciona con apenas 10 o 15 valores y muestra con claridad los extremos, donde suele estar el riesgo.

## Cuándo usarla

- Antes de un [análisis de capacidad](learn:capability-analysis-normal), una prueba t o una gráfica de control de individuos, para revisar el supuesto de normalidad.
- Con muestras pequeñas, donde un [histograma](learn:histogram) es demasiado grueso para juzgar la forma.
- Para comparar distribuciones candidatas (normal, lognormal, Weibull) con los mismos datos, como en la [identificación de distribución individual](learn:individual-distribution-identification) o el [análisis de confiabilidad](learn:reliability-distribution-analysis).
- Para leer percentiles en la recta ajustada, como la resistencia que supera el 99% de las piezas.

## Cómo funciona

1. Ordena los n valores de menor a mayor: x₍₁₎ ≤ x₍₂₎ ≤ … ≤ x₍ₙ₎.
2. Asigna a cada valor ordenado una posición de graficación, una estimación de la proporción de la población por debajo de él. Este artículo usa rangos medianos (aproximación de Benard), comunes en calidad y confiabilidad:

```formula
pᵢ = (i − 0.3) / (n + 0.4)
```

Existen otras convenciones, como (i − 0.5) / n o i / (n + 1); difieren un poco en los extremos y casi nada en el centro.

3. Convierte cada posición en el valor correspondiente de la distribución estándar. Para la normal es la puntuación normal zᵢ = Φ⁻¹(pᵢ), que es lo que devuelve NORMINV(pᵢ).
4. Grafica xᵢ contra zᵢ. El eje vertical suele rotularse en porcentaje (1, 5, 10, 50, 90, 95, 99) pero espaciado como z, por eso las marcas de porcentaje se amontonan en el centro.
5. Dibuja una recta de referencia. Una opción común es la distribución ajustada misma: para la normal, la recta que pasa por la media en 50% con una pendiente fijada por la desviación estándar, de modo que pasa por x̄ − s en 15.9% y por x̄ + s en 84.1%. Una recta de mínimos cuadrados por los puntos es otra opción.

Una prueba formal, como Anderson-Darling, añade un valor p; consulta la [prueba de normalidad](learn:normality-test).

## Ejemplo

Un centro de servicio de acero prueba la resistencia a la tensión de 12 probetas de una colada. El pedido exige al menos 395 MPa. Los resultados, en MPa: 406, 414, 400, 417, 420, 409, 415, 414, 409, 406, 398, 422. Su media es 410.8 MPa y su desviación estándar 7.51 MPa.

| Rango i | Resistencia (MPa) | Posición pᵢ | Puntuación normal zᵢ |
| --- | --- | --- | --- |
| 1 | 398 | 5.6% | −1.585 |
| 2 | 400 | 13.7% | −1.093 |
| 3 | 406 | 21.8% | −0.780 |
| 4 | 406 | 29.8% | −0.529 |
| 5 | 409 | 37.9% | −0.308 |
| 6 | 409 | 46.0% | −0.101 |
| 7 | 414 | 54.0% | 0.101 |
| 8 | 414 | 62.1% | 0.308 |
| 9 | 415 | 70.2% | 0.529 |
| 10 | 417 | 78.2% | 0.780 |
| 11 | 420 | 86.3% | 1.093 |
| 12 | 422 | 94.4% | 1.585 |

Para el primer valor, p₁ = (1 − 0.3) / 12.4 = 0.056, y Φ⁻¹(0.056) = −1.585. Los valores empatados, como las dos probetas de 406 MPa, simplemente toman rangos consecutivos.

```chart
{"type": "scatter", "title": "Gráfica de probabilidad normal de la resistencia a la tensión", "x": [398, 400, 406, 406, 409, 409, 414, 414, 415, 417, 420, 422], "y": [-1.585, -1.093, -0.78, -0.529, -0.308, -0.101, 0.101, 0.308, 0.529, 0.78, 1.093, 1.585], "fit": true, "xLabel": "Resistencia a la tensión (MPa)", "yLabel": "Puntuación normal (z)"}
```

La gráfica usa puntuaciones normales en el eje vertical; z = 0 corresponde al 50%, y z = ±1.585 al 5.6% y al 94.4%. Los puntos siguen de cerca la recta, sin curvarse en ningún extremo; la correlación entre los valores y sus puntuaciones normales es 0.986. Doce puntos no pueden probar la normalidad, pero nada aquí la contradice.

Con la normal ajustada (media 410.8, desviación estándar 7.51), la recta cruza 395 MPa en z = (395 − 410.8) / 7.51 = −2.11, lo que corresponde a cerca del 1.7% de la población por debajo del mínimo. El percentil 1 estimado es 393.4 MPa. Así que, aunque todas las probetas pasaron, es probable que la colada tenga una pequeña parte de material por debajo de 395 MPa, algo que vale la pena comentar con la acería.

## Cómo interpretar los resultados

### En palabras sencillas

Las 12 probetas siguen de cerca la línea recta, sin curvarse en ningún extremo, así que una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) les queda; doce puntos no pueden probarlo, pero nada lo contradice. Leído de esa línea, cerca de 1.7% del acero de esta colada quedaría debajo del mínimo de 395 MPa, aunque todas las probetas pasaron. Esa proporción es un pronóstico de la curva, no algo observado, pero vale la pena comentarlo con la acería. Si los puntos se hubieran alejado en un extremo, o formado dos líneas, la curva no se ajustaría y no se podría confiar en su pronóstico del extremo débil.

### Los detalles

- **Recta:** la distribución ajusta. Pequeñas ondulaciones alrededor de la recta son normales en muestras pequeñas.
- **Curva en forma de arco:** los datos están sesgados. Puntos que se apartan en el extremo superior indican una cola larga a la derecha; considera una gráfica lognormal o Weibull.
- **Forma de S:** las colas son más ligeras o más pesadas que las de la normal. Colas ligeras suelen indicar una distribución truncada, por ejemplo después de retirar las piezas fuera de especificación.
- **Dos tramos rectos con un salto:** una mezcla de dos poblaciones, como dos máquinas.
- **Puntos en escalones horizontales:** valores registrados con poca resolución; los escalones son el redondeo.
- **Un punto lejos de la recta en un extremo:** un posible valor atípico. Revisa su registro antes de decidir.

## Errores comunes

- **Esperar una recta perfecta.** Las muestras aleatorias oscilan, sobre todo en los extremos. Juzga los patrones sistemáticos, no puntos sueltos, y usa la [prueba de normalidad](learn:normality-test) para obtener un valor p.
- **Sobreinterpretar muestras grandes.** Con cientos de valores, desviaciones mínimas de la normalidad se notan con claridad y una prueba puede rechazar aunque la desviación no importe para la decisión.
- **Ignorar las colas.** Los extremos de la gráfica determinan las estimaciones de tasas de defectos y de capacidad. Una curva ahí importa más que el ajuste en el centro.
- **Comparar gráficas con distintas posiciones de graficación.** Averigua qué convención usa una herramienta antes de comparar sus percentiles con los de otra.
- **Graficar datos de un proceso inestable.** Un proceso con deriva puede parecer no normal. Revisa primero la estabilidad con una gráfica de control.

## Preguntas frecuentes

### ¿Cómo sé si mis datos son normales con una gráfica de probabilidad?

Si los puntos quedan cerca de una recta sin curva sistemática, forma de S ni quiebre, la distribución normal es un modelo razonable. Una prueba de normalidad da un valor p para la misma pregunta.

### ¿Qué son las posiciones de graficación?

Estimaciones de la proporción de la población por debajo de cada valor ordenado. Los rangos medianos, (i − 0.3) / (n + 0.4), son comunes en calidad; otras fórmulas dan resultados muy parecidos.

### ¿Por qué el eje de porcentaje tiene espacios desiguales?

Porque está escalado con la inversa de la distribución normal acumulada. Pasos iguales en z corresponden a pasos desiguales en porcentaje, y eso es lo que hace que los datos normales queden sobre una recta.

### ¿Puedo hacer una gráfica de probabilidad para otras distribuciones?

Sí. Sustituye las puntuaciones normales por la inversa de la función acumulada de la otra distribución, a menudo después de transformar los datos con logaritmos, como en las gráficas lognormal y Weibull.
