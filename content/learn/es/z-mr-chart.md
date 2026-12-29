---
title: Gráfica Z-MR: gráficas de control para corridas cortas
description: Cómo la gráfica Z-MR estandariza mediciones de distintos productos para que las corridas cortas compartan una gráfica, con un ejemplo de llenado de 3 tamaños.
slug: grafica-z-mr
category: control-charts
tools: stat.control-charts.individuals.z-mr
related: i-mr-chart, individuals-chart, moving-range-chart, choosing-a-control-chart, spc-implementation-guide
updated: 2026-12-02
---

Una **gráfica Z-MR** es una gráfica de individuos y rango móvil para valores estandarizados. Cada medición se convierte en un valor z, el número de desviaciones estándar que la separan de la media de su propio producto, para que piezas con objetivos y dispersiones distintas puedan compartir una gráfica. Es la respuesta estándar a las corridas cortas de producción, donde ningún producto hace suficientes piezas seguidas para llenar su propia gráfica.

## En palabras sencillas

Una línea que hace varios productos en corridas cortas nunca hace suficientes piezas seguidas de un solo producto para llenar una gráfica propia. Esta gráfica los pone todos en una sola convirtiendo cada medición en una puntuación: qué tan lejos queda del promedio de costumbre de su propio producto, contado en la dispersión de costumbre de ese producto. Una puntuación de 0 queda justo en el valor de costumbre del producto, y una de 1 queda una dispersión de costumbre arriba. Es como comparar corredores de distintas edades por cómo les va contra otros de su edad y no por sus tiempos sin más. Una segunda gráfica abajo sigue los saltos entre puntuaciones seguidas.

## Cuándo usarla

- Una máquina o línea hace varios productos en lotes pequeños: distintos tamaños de botella, distintos números de parte, distintas recetas.
- Cada producto tiene una media y una desviación estándar conocidas o estimables, pero ninguno corre lo bastante para tener su propia [gráfica I-MR](learn:i-mr-chart).
- Quieres vigilar el proceso (la máquina, la llenadora, el horno) más que cada producto, para que un problema común a todos aparezca como un solo patrón.

Si todos los productos tienen más o menos la misma desviación estándar, también sirve una gráfica de diferencias más sencilla (cada valor menos el objetivo de su producto). Si un producto corre lo suficiente, dale su propia [gráfica I-MR](learn:i-mr-chart).

## Cómo funciona

Para cada medición x del producto j, con media μⱼ y desviación estándar σⱼ:

```formula
z = (x − μⱼ) / σⱼ
```

μⱼ y σⱼ salen del historial (corridas anteriores de ese producto) o de los datos actuales de cada producto, por ejemplo el rango móvil promedio del producto dividido entre 1.128. Usa la media histórica o el objetivo como μⱼ, pero elige uno y mantenlo: si usas el objetivo, un producto fuera de objetivo aparece como un corrimiento.

Una vez que cada valor es un valor z, las gráficas son una I-MR con parámetros fijos y conocidos:

```formula
Gráfica Z:   LC = 0    LCS = +3    LCI = −3
Gráfica MR:  LC = d₂ = 1.128    LCS = D₂ = 3.686    LCI = 0
```

D₂ = d₂ + 3d₃ = 1.128 + 3 × 0.8525 es el límite superior del rango de dos valores cuando σ = 1. Si en cambio estimas σ con los propios valores z, usa LCS = 3.267 MR̄ como en cualquier gráfica MR.

La gráfica Z es una gráfica de individuos en unidades de desviación estándar, así que aplican las ocho [pruebas de causas especiales](learn:special-cause-tests), con zonas en ±1 y ±2. Las rachas pueden cruzar cambios de producto; justo de eso se trata. En la gráfica MR, usa solo la prueba 1.

## Ejemplo

Una maquiladora llena detergente líquido en una línea de llenado por tiempo y presión, en tres tamaños de botella. El volumen se revisa una vez por tarima. Por corridas anteriores, la planta conoce la media y la desviación estándar de cada tamaño:

| Muestras | Tamaño | μ (mL) | σ (mL) | Volúmenes medidos (mL) |
| --- | --- | --- | --- | --- |
| 1–6 | 1 L | 1005.0 | 2.5 | 1005.6, 1006.7, 1003.5, 1002.7, 1000.0, 1007.4 |
| 7–13 | 250 mL | 252.0 | 1.0 | 252.0, 252.2, 251.2, 253.2, 252.9, 251.9, 251.4 |
| 14–19 | 500 mL | 503.0 | 1.6 | 504.5, 503.8, 505.1, 504.1, 506.0, 504.5 |
| 20–24 | 1 L | 1005.0 | 2.5 | 1007.4, 1012.1, 1006.4, 1004.3, 1009.2 |

La muestra 1 se vuelve z = (1005.6 − 1005.0) / 2.5 = 0.24; la muestra 7, (252.0 − 252.0) / 1.0 = 0; la muestra 14, (504.5 − 503.0) / 1.6 = 0.94.

```chart
{"type": "control", "title": "Gráfica Z del volumen de llenado, tres tamaños de botella", "y": [0.24, 0.68, -0.6, -0.92, -2.0, 0.96, 0.0, 0.2, -0.8, 1.2, 0.9, -0.1, -0.6, 0.94, 0.5, 1.31, 0.69, 1.88, 0.94, 0.96, 2.84, 0.56, -0.28, 1.68], "flags": [null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, null, "2", null, null], "center": 0, "ucl": 3, "lcl": -3, "xLabel": "Muestra", "yLabel": "Z (desviaciones estándar)"}
```

```chart
{"type": "control", "title": "Gráfica MR de los valores Z", "y": [0.44, 1.28, 0.32, 1.08, 2.96, 0.96, 0.2, 1.0, 2.0, 0.3, 1.0, 0.5, 1.54, 0.44, 0.81, 0.62, 1.19, 0.94, 0.02, 1.88, 2.28, 0.84, 1.96], "x": ["2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24"], "center": 1.128, "ucl": 3.686, "lcl": 0, "xLabel": "Muestra", "yLabel": "Rango móvil de Z"}
```

Ningún punto sale de los límites de ±3, y la gráfica MR está en control. Pero de la muestra 14 a la 22, nueve valores z seguidos quedan arriba de cero, cruzando el cambio de botellas de 500 mL a 1 L. La prueba 2 da una señal en la muestra 22. La corrida corta de ningún producto lo habría mostrado: la de 500 mL tuvo solo seis muestras, y la segunda de 1 L llevaba solo tres en ese momento. Algo común a la línea empujaba hacia arriba todos los llenados. La bitácora de mantenimiento muestra que antes de la muestra 14 se cambió el sensor de nivel del tanque pulmón y el nuevo punto de ajuste quedó demasiado alto; una llenadora por tiempo y presión entrega más líquido cuando sube la presión de la columna.

## Cómo interpretar los resultados

### En palabras sencillas

Ninguna puntuación pasó de 3 para ningún lado, y los saltos entre puntuaciones se quedaron ordinarios. Pero de la muestra 14 a la 22, nueve puntuaciones seguidas quedaron arriba de 0, a través del cambio de botellas de 500 mL a 1 L, una racha que una línea estable rara vez haría por casualidad. La corrida corta de ningún producto lo habría mostrado, porque la de 500 mL tuvo solo seis muestras. Algo común a la línea empujaba todos los llenados hacia arriba: el sensor de nivel del tanque de reserva se cambió antes de la muestra 14 con su nivel ajustado demasiado alto, lo que sube la presión y el llenado. Corrige el ajuste del nivel, y revisa el promedio y la dispersión de costumbre de cada producto antes de culpar a la línea por un salto en un cambio de producto.

### Los detalles

- **Un z más allá de ±3** es un llenado lejos de lo normal para su propio producto, sea cual sea el producto.
- **Rachas que cruzan cambios de producto** (pruebas 2, 5 y 6) apuntan al equipo compartido, no al ajuste de un producto.
- **Rachas dentro de un solo producto** apuntan al ajuste de ese producto: un objetivo o una receta equivocados.
- **Un rango móvil grande en un cambio de producto** puede indicar que la μⱼ de un producto está mal. Revisa los valores históricos antes de culpar al proceso.
- **Lo que imprime StatLab.** Estadísticas › Gráficas de control › Gráficas de variables para individuos › Gráfica Z-MR, con el tamaño de botella como columna de partes y las medias y desviaciones estándar históricas dadas en columnas, da los valores z de arriba; ninguno pasa ±3, y la gráfica de rangos móviles va alrededor de 1.128 con un límite superior de 3.686. Sin los valores conocidos, la desviación estándar se puede estimar igual para todos los tamaños, por tamaño, por corrida o relativa al tamaño.

## Errores comunes

- **σⱼ equivocada o vieja.** Si se subestima la σ de un producto, sus puntos se ven extremos en la gráfica Z. Actualiza los parámetros de cada producto conforme se acumulan corridas.
- **Estandarizar con el objetivo cuando el proceso nunca corre en el objetivo.** Entonces todos los valores de ese producto quedan fuera del centro. Corrige el ajuste o usa la media histórica.
- **Mezclar procesos.** Estandarizar datos de máquinas distintas en una gráfica esconde las diferencias entre máquinas. Usa una gráfica Z-MR por proceso.
- **Olvidar el orden.** La gráfica debe seguir el orden de producción a través de los cambios de producto, o las pruebas de rachas y los rangos móviles pierden su sentido.

## Preguntas frecuentes

### ¿Qué diferencia hay entre una gráfica Z-MR y una gráfica de diferencias?

Una gráfica de diferencias resta el objetivo de cada producto pero deja los valores en sus unidades originales. Funciona cuando todos los productos tienen desviaciones estándar parecidas. La gráfica Z-MR además divide entre la σ de cada producto, así que productos con dispersiones distintas pueden compartir una gráfica.

### ¿Cuántos valores pasados necesito para la σ de cada producto?

Todos los que puedas; 20 o más es una buena meta. Con menos, estima σ con los rangos móviles dentro de las corridas de cada producto y trata los límites como provisionales.

### ¿Por qué los límites de la gráfica Z siempre son ±3?

Porque cada valor z ya está medido en desviaciones estándar de su propio producto. Tres desviaciones estándar valen 3 en esta escala para cualquier producto.

### ¿Puedo calcular la capacidad con una gráfica Z-MR?

No directamente. La capacidad depende de la especificación de cada producto, así que calcúlala por producto, con sus propios datos, en un [análisis de capacidad](learn:capability-analysis-normal).
