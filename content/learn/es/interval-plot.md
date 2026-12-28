---
title: Gráfica de intervalos: intervalos de confianza por grupo
description: Cómo una gráfica de intervalos muestra intervalos de confianza o barras de error estándar por grupo, con un ejemplo de dureza y por qué el traslape engaña.
slug: grafica-de-intervalos
category: graphs
tools: graph.interval
related: confidence-intervals-explained, individual-value-plot, one-way-anova, two-sample-t-test, boxplot
updated: 2026-12-02
---

Una **gráfica de intervalos** muestra, para cada grupo, la media como un símbolo y una barra vertical a su alrededor. La barra suele ser un intervalo de confianza del 95% para la media, el rango de medias del proceso compatibles con los datos; a veces es, en cambio, un error estándar hacia cada lado. Responde "¿dónde está el promedio de cada grupo y con qué precisión lo conocemos?", no "¿cuánto varían las piezas individuales?".

## En palabras sencillas

Una gráfica de intervalos muestra el promedio de cada grupo como un punto con una barra alrededor. La barra muestra con qué precisión los datos fijan ese promedio: es el rango que atrapa el promedio verdadero 95 veces de cada 100. Así que la gráfica responde "¿dónde está el promedio de cada grupo y qué tan seguros estamos?", no "¿cuánto varían las piezas individuales?". Las barras cortas salen de muchos valores o de valores parejos; las largas, de pocos o dispersos.

## Cuándo usarla

- Comparas las medias de varios grupos, como máquinas, hornos, proveedores o ajustes, y quieres mostrar la incertidumbre de cada media.
- Reportas resultados de una prueba a personas que necesitan los promedios y una idea de qué tan firmes son.
- Quieres un complemento gráfico para un [ANOVA de un factor](learn:one-way-anova) o una [prueba t de 2 muestras](learn:two-sample-t-test).

## Cómo funciona

Para cada grupo con n valores, media x̄ y desviación estándar s:

```formula
Error estándar:                  EE = s / √n
Intervalo de confianza del 95%:  x̄ ± t(0.975, n − 1) × EE
Barra de error estándar:         x̄ ± EE
```

t(0.975, n − 1) es el percentil 97.5 de la distribución t de Student con n − 1 grados de libertad. Es mayor que el valor normal de 1.96 en muestras pequeñas, lo que ensancha el intervalo para tomar en cuenta que s se estima con los datos: 2.571 para n = 6, 2.262 para n = 10, 2.045 para n = 30.

Dos decisiones cambian las barras, así que una buena gráfica indica cuál usa:

- **Intervalo de confianza o error estándar.** Una barra de ±1 EE es más o menos un intervalo del 68% en muestras grandes, y menos en muestras pequeñas (cerca del 64% para n = 6). Un intervalo de confianza del 95% es más ancho y más fácil de interpretar.
- **La s de cada grupo o una s combinada.** Con la desviación estándar de cada grupo, como en este artículo, un grupo ruidoso muestra una barra más ancha. Una desviación estándar combinada (la que usa el [ANOVA](learn:one-way-anova)) da el mismo ancho a todos los grupos del mismo tamaño y más grados de libertad, lo cual está bien cuando las dispersiones realmente se parecen.

## Ejemplo

Un taller de tratamiento térmico opera cuatro hornos. Para comprobar que dan la misma dureza, una metalurgista templa 6 pernos de prueba en cada horno y mide la dureza Rockwell C. El requisito es de 57 a 60 HRC.

| Horno | Dureza (HRC) |
| --- | --- |
| F1 | 57.8, 57.5, 58.1, 58.4, 58.8, 58.3 |
| F2 | 58.4, 58.3, 58.9, 59.3, 58.7, 58.1 |
| F3 | 56.5, 58.1, 57.2, 56.1, 57.0, 56.4 |
| F4 | 57.2, 59.4, 57.8, 59.1, 56.9, 58.6 |

Con n = 6, t(0.975, 5) = 2.571. Para F3, s = 0.719 y EE = 0.719 / √6 = 0.294, así que el intervalo es 56.88 ± 2.571 × 0.294 = 56.88 ± 0.755. La gráfica completa, en números:

| Horno | Media | Desv. est. | EE | IC del 95% para la media | Media ± 1 EE |
| --- | --- | --- | --- | --- | --- |
| F1 | 58.15 | 0.459 | 0.188 | 57.67 a 58.63 | 57.96 a 58.34 |
| F2 | 58.62 | 0.440 | 0.180 | 58.15 a 59.08 | 58.44 a 58.80 |
| F3 | 56.88 | 0.719 | 0.294 | 56.13 a 57.64 | 56.59 a 57.18 |
| F4 | 58.17 | 1.025 | 0.418 | 57.09 a 59.24 | 57.75 a 58.59 |

En la gráfica, cada horno tiene un punto en su media y una barra que cubre su intervalo del 95%. Destacan tres cosas:

- **F3 está bajo.** Su intervalo, de 56.13 a 57.64, queda debajo de los de F1 y F2 sin tocarlos, y su media está por debajo del mínimo de 57 HRC. Tres de sus seis pernos quedan bajo 57.
- **F4 tiene la barra más ancha.** Su media coincide con la de F1, pero sus pernos van de 56.9 a 59.4, así que su media se conoce con menos precisión. Es un problema de consistencia, distinto del problema de nivel de F3.
- **Las barras de EE parecen más tajantes.** Aquí las barras de ±1 EE son unas 2.6 veces más cortas que los intervalos del 95%, así que con barras de EE F3 y F4 parecen claramente separados aunque sus intervalos del 95% se traslapan.

Si se trataran las dispersiones como iguales, la desviación estándar combinada sería 0.702 con 20 grados de libertad, y todos los hornos tendrían la misma semiamplitud: 2.086 × 0.702 / √6 = 0.598 HRC.

## Cómo interpretar los resultados

### En palabras sencillas

El horno F3 trabaja bajo: toda su barra, de 56.1 a 57.6 HRC, queda debajo de las barras de F1 y F2, y su promedio está debajo del mínimo de 57 HRC, con tres de sus seis pernos por debajo. El horno F4 tiene el promedio correcto pero la barra más larga, porque sus pernos se dispersan mucho: un problema de uniformidad más que de nivel. Que las barras se encimen no prueba que dos promedios sean iguales, así que compara un par directamente cuando importe: F3 y F4 se enciman un poco, y aun así una comparación directa los encuentra distintos. Investiga la temperatura de F3 y la uniformidad de F4.

### Los detalles

- **Lee las barras como incertidumbre de la media, no como la dispersión de las piezas.** Los pernos individuales de F4 van mucho más allá de su intervalo. Para la variación entre piezas, mira una [gráfica de valores individuales](learn:individual-value-plot) o una [gráfica de caja](learn:boxplot).
- **Intervalos que no se traslapan** indican una diferencia real entre esas medias.
- **Intervalos que se traslapan no prueban que las medias sean iguales.** F3 y F4 se traslapan de 57.09 a 57.64, pero una prueba t de 2 muestras (Welch) entre esos dos hornos da t = 2.51 con 8.96 grados de libertad y p = 0.033. Prueba la diferencia directamente.
- **El ancho habla de la precisión.** Un intervalo ancho viene de un grupo ruidoso, de una muestra pequeña o de ambos.

## Errores comunes

- **No decir qué son las barras.** Una barra de ±1 EE y un intervalo de confianza del 95% difieren por un factor de 2 a 2.6 en muestras pequeñas. Rotula la gráfica.
- **Juzgar la significancia por el traslape.** Usa la prueba y, con muchos grupos, un método que controle la tasa de error global, como las comparaciones de Tukey después del [ANOVA](learn:one-way-anova).
- **Esconder los datos.** Con 6 valores por grupo, muestra también los puntos; un grupo partido o un valor atípico cambian la historia.
- **Usar una gráfica de barras con barras de error.** Una barra que empieza en cero añade tinta sin información sobre la incertidumbre de la media. Los puntos con intervalos son más claros.

## Preguntas frecuentes

### ¿Qué diferencia hay entre barras de error e intervalos de confianza?

"Barras de error" es un término general. Pueden mostrar una desviación estándar, un error estándar o un intervalo de confianza. Un intervalo de confianza del 95% usa la distribución t y mide unos dos errores estándar hacia cada lado en muestras moderadas.

### ¿Por qué el intervalo se basa en la distribución t?

Porque la desviación estándar se estima con la misma muestra pequeña. La distribución t toma en cuenta esa incertidumbre adicional; en muestras grandes se acerca a la normal. Consulta [intervalos de confianza explicados](learn:confidence-intervals-explained).

### Si dos intervalos del 95% se traslapan, ¿la diferencia no es significativa?

No necesariamente. Dos intervalos pueden traslaparse bastante y la diferencia ser significativa al 5%, como muestran F3 y F4. Cuando no se traslapan en absoluto, una prueba normalmente encontrará la diferencia significativa.

### ¿Uso desviaciones estándar combinadas o individuales?

Usa las individuales cuando los grupos pueden diferir en dispersión, como aquí. Usa una combinada cuando una [prueba de varianzas iguales](learn:test-for-equal-variances) y la gráfica muestran dispersiones parecidas; da intervalos más angostos y estables.
